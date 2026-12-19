//! IOCTL workbench commands.

use kernellab_contracts::{AppError, FindingRecord};
use kernellab_services::{ioctl::IoctlService, IoctlDecode};
use tauri::State;

use crate::commands::persist_findings;
use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub fn decode_ioctl(raw: u32) -> IoctlDecode {
    IoctlService.decode(raw)
}

#[tauri::command]
pub fn decode_ioctl_hex(input: String) -> Result<IoctlDecode, CommandError> {
    IoctlService.decode_hex(&input).map_err(CommandError::from)
}

#[tauri::command]
pub fn encode_ioctl(
    device_type: u32,
    function: u32,
    access: String,
    method: String,
) -> Result<IoctlDecode, CommandError> {
    IoctlService
        .encode(device_type, function, &access, &method)
        .map_err(CommandError::from)
}

/// Returns design findings without persisting them (live preview).
#[tauri::command]
pub fn ioctl_findings(raw: u32) -> Vec<FindingRecord> {
    IoctlService.findings(raw)
}

/// Persists design findings for the findings explorer.
#[tauri::command]
pub fn analyze_ioctl(
    state: State<'_, AppState>,
    raw: u32,
) -> Result<Vec<FindingRecord>, CommandError> {
    let findings = state.registry.ioctl.findings(raw);

    if findings.is_empty() {
        return Ok(findings);
    }

    let resolved = state.registry.findings.upsert_many(findings);
    persist_findings(&state.store, &resolved)?;

    let detail = format!("raw=0x{raw:08X}; findings={}", resolved.len());
    let event = state.registry.audit.record(
        "ioctl.analyze",
        Some("local-analyst".to_string()),
        Some(detail),
    );
    crate::commands::persist_audit(&state.store, &event);

    Ok(resolved)
}

/// Rejects malformed analysis requests early with a typed error.
pub fn validate_raw(raw: u32) -> Result<u32, AppError> {
    if raw == 0 {
        return Err(AppError::InvalidInput(
            "IOCTL code must not be zero".to_string(),
        ));
    }
    Ok(raw)
}
