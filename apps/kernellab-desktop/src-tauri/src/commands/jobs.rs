//! Job history and cancellation commands.

use kernellab_contracts::{AnalysisEvent, AnalysisEventName, AppError, JobRecord, JobState};
use kernellab_store::repositories::jobs as job_repo;
use tauri::{AppHandle, State};

use crate::commands::{parse_uuid, persist_audit, persist_job};
use crate::errors::CommandError;
use crate::events::emit_analysis;
use crate::state::AppState;

#[tauri::command]
pub async fn list_jobs(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<JobRecord>, CommandError> {
    let limit = limit.unwrap_or(50);
    let live = state.jobs.list(0).await;
    let connection = state.store.connect()?;
    let stored = job_repo::list(&connection, 0)?;

    let mut merged: std::collections::HashMap<uuid::Uuid, JobRecord> =
        stored.into_iter().map(|job| (job.id, job)).collect();
    for job in live {
        merged.insert(job.id, job);
    }

    let mut jobs: Vec<JobRecord> = merged.into_values().collect();
    jobs.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.id.to_string().cmp(&left.id.to_string()))
    });
    if limit > 0 && jobs.len() > limit {
        jobs.truncate(limit);
    }
    Ok(jobs)
}

#[tauri::command]
pub async fn get_job(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<JobRecord>, CommandError> {
    let id = parse_uuid(&id, "job")?;

    if let Some(job) = state.jobs.get(id).await {
        return Ok(Some(job));
    }

    let connection = state.store.connect()?;
    Ok(job_repo::get(&connection, &id.to_string())?)
}

#[tauri::command]
pub async fn cancel_job(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<JobRecord, CommandError> {
    let id = parse_uuid(&id, "job")?;

    let job = match state.jobs.cancel(id).await {
        Ok(job) => job,
        Err(AppError::NotFound(message)) => {
            // Jobs restored from SQLite are not live in the engine; report their
            // persisted terminal state instead of a misleading not-found error.
            let connection = state.store.connect()?;
            if let Some(stored) = job_repo::get(&connection, &id.to_string())? {
                return Err(CommandError::new(
                    "invalid_input",
                    format!(
                        "invalid input: cannot cancel job {} in state {}",
                        stored.id,
                        stored.state.as_str()
                    ),
                ));
            }
            return Err(CommandError::from(AppError::NotFound(message)));
        }
        Err(other) => return Err(CommandError::from(other)),
    };

    persist_job(&state.store, &job)?;

    let event = AnalysisEvent::new(id, AnalysisEventName::Cancelled)
        .with_state(JobState::Cancelled)
        .with_message("Job cancelled by analyst.");
    emit_analysis(&app, event);

    let audit = state.registry.audit.record(
        "job.cancel",
        Some("local-analyst".to_string()),
        Some(format!("job={id}")),
    );
    persist_audit(&state.store, &audit);

    Ok(job)
}
