//! Settings commands.

use kernellab_contracts::AppSettings;
use kernellab_store::repositories::settings as settings_repo;
use tauri::State;

use crate::commands::persist_audit;
use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppSettings {
    state.registry.settings.get()
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, CommandError> {
    let updated = state.registry.settings.update(settings)?;

    if let Ok(connection) = state.store.connect() {
        if let Err(error) = settings_repo::save(&connection, &updated) {
            tracing::warn!(%error, "failed to persist settings");
        }
    }

    let event = state.registry.audit.record(
        "settings.update",
        Some("local-analyst".to_string()),
        Some(format!(
            "theme={}; log_level={}; verify_signatures={}",
            updated.theme.as_str(),
            updated.log_level,
            updated.verify_signatures
        )),
    );
    persist_audit(&state.store, &event);

    Ok(updated)
}

#[tauri::command]
pub fn settings_path(state: State<'_, AppState>) -> String {
    state.settings_file.to_string_lossy().into_owned()
}
