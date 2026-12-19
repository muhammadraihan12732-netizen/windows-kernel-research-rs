//! Evidence import and listing commands.

use std::path::PathBuf;

use kernellab_contracts::{AppError, EvidenceMetadata};
use kernellab_store::repositories::evidence as evidence_repo;
use tauri::State;

use crate::commands::{parse_uuid, persist_audit};
use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub async fn import_evidence(
    state: State<'_, AppState>,
    path: String,
    case_id: String,
    notes: Option<String>,
) -> Result<EvidenceMetadata, CommandError> {
    if path.trim().is_empty() {
        return Err(CommandError::new(
            "invalid_input",
            "evidence path must not be empty",
        ));
    }

    let metadata = state
        .registry
        .evidence
        .import_with_notes(PathBuf::from(&path), case_id, notes)
        .await?;

    let connection = state.store.connect()?;
    evidence_repo::upsert(&connection, &metadata).map_err(CommandError::from)?;

    let event = state.registry.audit.record(
        "evidence.import",
        Some("local-analyst".to_string()),
        Some(format!(
            "case={}; sha256={}; bytes={}",
            metadata.case_id, metadata.sha256, metadata.size_bytes
        )),
    );
    persist_audit(&state.store, &event);

    Ok(metadata)
}

#[tauri::command]
pub fn list_evidence(state: State<'_, AppState>) -> Result<Vec<EvidenceMetadata>, CommandError> {
    let mut items = state.registry.evidence.list();

    if let Ok(connection) = state.store.connect() {
        for stored in evidence_repo::list(&connection, 0)? {
            if !items.iter().any(|item| {
                item.id == stored.id || item.sha256.eq_ignore_ascii_case(&stored.sha256)
            }) {
                items.push(stored);
            }
        }
    }

    items.sort_by(|left, right| right.imported_at.cmp(&left.imported_at));
    Ok(items)
}

#[tauri::command]
pub fn get_evidence(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<EvidenceMetadata>, CommandError> {
    let id = parse_uuid(&id, "evidence")?;

    if let Some(item) = state.registry.evidence.get(id) {
        return Ok(Some(item));
    }

    let connection = state.store.connect()?;
    Ok(evidence_repo::get(&connection, &id.to_string())?)
}

#[tauri::command]
pub fn evidence_count(state: State<'_, AppState>) -> usize {
    state.registry.evidence.len()
}

pub(crate) fn require_case_id(case_id: &str) -> Result<(), AppError> {
    if case_id.trim().is_empty() {
        return Err(AppError::InvalidInput(
            "case_id must not be empty".to_string(),
        ));
    }
    Ok(())
}
