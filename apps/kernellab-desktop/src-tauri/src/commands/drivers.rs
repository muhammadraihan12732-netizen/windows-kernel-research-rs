//! Driver inventory commands.

use std::fs;
use std::path::PathBuf;

use kernellab_contracts::{AppError, BaselineDiffSummary, DriverInventoryView};
use tauri::State;

use crate::commands::persist_audit;
use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub async fn collect_driver_inventory(
    state: State<'_, AppState>,
) -> Result<DriverInventoryView, CommandError> {
    let view = state.registry.drivers.collect().await?;

    let event = state.registry.audit.record(
        "driver.collect",
        Some("local-analyst".to_string()),
        Some(format!(
            "host={}; drivers={}",
            view.host.computer_name,
            view.drivers.len()
        )),
    );
    persist_audit(&state.store, &event);

    Ok(view)
}

#[tauri::command]
pub async fn import_driver_inventory(
    state: State<'_, AppState>,
    path: String,
) -> Result<DriverInventoryView, CommandError> {
    let path = require_path(path)?;
    let view = state.registry.drivers.import(path.clone()).await?;

    let event = state.registry.audit.record(
        "driver.import",
        Some("local-analyst".to_string()),
        Some(format!(
            "path={}; drivers={}",
            path.display(),
            view.drivers.len()
        )),
    );
    persist_audit(&state.store, &event);

    Ok(view)
}

#[tauri::command]
pub fn get_driver_inventory(state: State<'_, AppState>) -> Option<DriverInventoryView> {
    state.registry.drivers.current_view()
}

#[tauri::command]
pub fn get_driver_baseline(state: State<'_, AppState>) -> Option<DriverInventoryView> {
    state.registry.drivers.baseline_view()
}

#[tauri::command]
pub fn get_driver_baseline_diff(state: State<'_, AppState>) -> Option<BaselineDiffSummary> {
    state.registry.drivers.diff()
}

#[tauri::command]
pub async fn save_driver_baseline(
    state: State<'_, AppState>,
    path: String,
) -> Result<DriverInventoryView, CommandError> {
    let path = require_path(path)?;
    let view = state.registry.drivers.save_baseline(path.clone()).await?;

    let event = state.registry.audit.record(
        "driver.baseline.save",
        Some("local-analyst".to_string()),
        Some(format!("path={}", path.display())),
    );
    persist_audit(&state.store, &event);

    Ok(view)
}

#[tauri::command]
pub async fn load_driver_baseline(
    state: State<'_, AppState>,
    path: String,
) -> Result<DriverInventoryView, CommandError> {
    let path = require_path(path)?;
    let view = state.registry.drivers.load_baseline(path.clone()).await?;

    let event = state.registry.audit.record(
        "driver.baseline.load",
        Some("local-analyst".to_string()),
        Some(format!(
            "path={}; drivers={}",
            path.display(),
            view.drivers.len()
        )),
    );
    persist_audit(&state.store, &event);

    Ok(view)
}

/// Exports the current inventory to JSON without modifying the source data.
#[tauri::command]
pub fn export_driver_inventory(
    state: State<'_, AppState>,
    path: String,
) -> Result<String, CommandError> {
    let path = require_path(path)?;
    let inventory =
        state.registry.drivers.current_raw().ok_or_else(|| {
            CommandError::from(AppError::NotFound("current driver inventory".into()))
        })?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| CommandError::new("io", error.to_string()))?;
    }
    let bytes = serde_json::to_vec_pretty(&inventory)?;
    fs::write(&path, bytes).map_err(|error| CommandError::new("io", error.to_string()))?;

    let event = state.registry.audit.record(
        "driver.inventory.export",
        Some("local-analyst".to_string()),
        Some(format!(
            "path={}; drivers={}",
            path.display(),
            inventory.driver_count()
        )),
    );
    persist_audit(&state.store, &event);

    Ok(path.to_string_lossy().into_owned())
}

fn require_path(value: String) -> Result<PathBuf, CommandError> {
    if value.trim().is_empty() {
        return Err(CommandError::new(
            "invalid_input",
            "file path must not be empty",
        ));
    }
    Ok(PathBuf::from(value))
}
