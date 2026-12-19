//! Finding explorer commands.

use kernellab_contracts::{AppError, FindingRecord, FindingStatus, SeverityCounts};
use kernellab_services::findings::FindingFilter;
use tauri::State;

use crate::commands::{parse_uuid, persist_audit, persist_findings};
use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub fn list_findings(
    state: State<'_, AppState>,
    filter: Option<FindingFilter>,
) -> Vec<FindingRecord> {
    state.registry.findings.list(&filter.unwrap_or_default())
}

#[tauri::command]
pub fn finding_counts(state: State<'_, AppState>) -> SeverityCounts {
    state.registry.findings.counts()
}

#[tauri::command]
pub fn update_finding_status(
    state: State<'_, AppState>,
    id: String,
    status: FindingStatus,
) -> Result<FindingRecord, CommandError> {
    let id = parse_uuid(&id, "finding")?;

    let updated =
        state
            .registry
            .findings
            .update_status(id, status)
            .map_err(|error| match error {
                AppError::NotFound(_) => {
                    CommandError::from(AppError::NotFound(format!("finding {id}")))
                }
                other => CommandError::from(other),
            })?;

    persist_findings(&state.store, std::slice::from_ref(&updated))?;

    let event = state.registry.audit.record(
        "finding.status",
        Some("local-analyst".to_string()),
        Some(format!("finding={id}; status={}", status.as_str())),
    );
    persist_audit(&state.store, &event);

    Ok(updated)
}
