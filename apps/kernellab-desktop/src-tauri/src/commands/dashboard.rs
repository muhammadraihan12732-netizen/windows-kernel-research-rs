//! Dashboard command.

use kernellab_contracts::DashboardSnapshot;
use kernellab_store::repositories::jobs as job_repo;
use tauri::State;

use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub async fn dashboard_snapshot(
    state: State<'_, AppState>,
) -> Result<DashboardSnapshot, CommandError> {
    let counts = {
        let connection = state.store.connect()?;
        job_repo::count_by_state(&connection)?
    };

    let running =
        counts.get("running").copied().unwrap_or(0) + counts.get("queued").copied().unwrap_or(0);
    let completed = counts.get("completed").copied().unwrap_or(0);
    let failed = counts.get("failed").copied().unwrap_or(0);

    Ok(state.registry.dashboard(running, completed, failed))
}
