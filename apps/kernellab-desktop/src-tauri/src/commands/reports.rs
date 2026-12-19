//! Report generation and history commands.

use kernellab_contracts::{AppError, FindingRecord, ReportFormat, ReportRecord};
use kernellab_store::repositories::reports as report_repo;
use tauri::State;

use crate::commands::persist_audit;
use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub fn generate_report(
    state: State<'_, AppState>,
    case_id: String,
    format: ReportFormat,
    findings: Option<Vec<FindingRecord>>,
) -> Result<ReportRecord, CommandError> {
    require_case_id_checked(&case_id)?;

    let selected = findings.unwrap_or_else(|| state.registry.findings.all());
    let report = state
        .registry
        .reports
        .generate(&case_id, selected, format, &state.reports_dir)?;

    if let Ok(connection) = state.store.connect() {
        if let Err(error) = report_repo::insert(&connection, &report) {
            tracing::warn!(%error, "failed to persist report metadata");
        }
    }

    let event = state.registry.audit.record(
        "report.generate",
        Some("local-analyst".to_string()),
        Some(format!(
            "case={}; format={}; findings={}; score={}",
            report.case_id,
            format.as_str(),
            report.findings.len(),
            report.overall_score
        )),
    );
    persist_audit(&state.store, &event);

    Ok(report)
}

#[tauri::command]
pub fn list_reports(state: State<'_, AppState>) -> Result<Vec<ReportRecord>, CommandError> {
    let mut reports = state.registry.reports.list();

    if let Ok(connection) = state.store.connect() {
        for stored in report_repo::list(&connection, 0)? {
            if !reports.iter().any(|report| report.id == stored.id) {
                reports.push(stored);
            }
        }
    }

    reports.sort_by(|left, right| right.generated_at.cmp(&left.generated_at));
    Ok(reports)
}

#[tauri::command]
pub fn get_report(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<ReportRecord>, CommandError> {
    let parsed = uuid::Uuid::parse_str(id.trim())
        .map_err(|_| CommandError::new("invalid_input", format!("invalid report id: {id}")))?;

    if let Some(report) = state
        .registry
        .reports
        .list()
        .into_iter()
        .find(|report| report.id == parsed)
    {
        return Ok(Some(report));
    }

    let connection = state.store.connect()?;
    Ok(report_repo::get(&connection, &parsed.to_string())?)
}

/// Local validation kept private so the command signature stays small.
fn require_case_id_checked(case_id: &str) -> Result<(), CommandError> {
    if case_id.trim().is_empty() {
        return Err(CommandError::from(AppError::InvalidInput(
            "case_id must not be empty".to_string(),
        )));
    }
    Ok(())
}
