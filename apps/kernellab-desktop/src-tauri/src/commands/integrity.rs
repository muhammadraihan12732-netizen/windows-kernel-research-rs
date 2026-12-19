//! Driver integrity commands.

use kernellab_contracts::{AppError, DriverInventoryView, FindingRecord, FindingSource};
use kernellab_services::adapters::driver_analyzer::inventory_view;
use tauri::State;

use crate::commands::{persist_audit, persist_findings_for_source};
use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub async fn enrich_driver_integrity(
    state: State<'_, AppState>,
    verify_signatures: bool,
) -> Result<DriverInventoryView, CommandError> {
    let inventory =
        state.registry.drivers.current_raw().ok_or_else(|| {
            CommandError::from(AppError::NotFound("current driver inventory".into()))
        })?;

    let enriched = state
        .registry
        .integrity
        .enrich(inventory, verify_signatures)
        .await?;

    state.registry.drivers.set_current(enriched.clone());
    let view = inventory_view(&enriched);

    let hashed = view
        .drivers
        .iter()
        .filter(|driver| driver.sha256.is_some())
        .count();
    let event = state.registry.audit.record(
        "driver.integrity.enrich",
        Some("local-analyst".to_string()),
        Some(format!(
            "drivers={}; hashed={}; signatures={verify_signatures}",
            view.drivers.len(),
            hashed
        )),
    );
    persist_audit(&state.store, &event);

    Ok(view)
}

#[tauri::command]
pub fn compare_driver_baseline(
    state: State<'_, AppState>,
) -> Result<Vec<FindingRecord>, CommandError> {
    let findings = state.registry.drivers.compare()?;

    let event = state.registry.audit.record(
        "driver.integrity.compare",
        Some("local-analyst".to_string()),
        Some(format!("findings={}", findings.len())),
    );
    persist_audit(&state.store, &event);

    Ok(findings)
}

/// Enriches the inventory, compares it with the loaded baseline, and stores the
/// resulting findings.
#[tauri::command]
pub async fn analyze_driver_integrity(
    state: State<'_, AppState>,
    verify_signatures: bool,
) -> Result<Vec<FindingRecord>, CommandError> {
    let inventory =
        state.registry.drivers.current_raw().ok_or_else(|| {
            CommandError::from(AppError::NotFound("current driver inventory".into()))
        })?;

    let enriched = state
        .registry
        .integrity
        .enrich(inventory, verify_signatures)
        .await?;
    state.registry.drivers.set_current(enriched);

    let findings = state.registry.drivers.compare()?;
    state
        .registry
        .findings
        .replace_by_source(FindingSource::DriverIntegrity, findings.iter().cloned());
    persist_findings_for_source(&state.store, FindingSource::DriverIntegrity, &findings)?;

    let event = state.registry.audit.record(
        "driver.integrity.analyze",
        Some("local-analyst".to_string()),
        Some(format!(
            "findings={}; signatures={verify_signatures}",
            findings.len()
        )),
    );
    persist_audit(&state.store, &event);

    Ok(findings)
}
