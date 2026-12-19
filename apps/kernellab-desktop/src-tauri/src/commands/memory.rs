//! Memory analysis commands and background job runner.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use kernellab_contracts::{
    AnalysisEvent, AnalysisEventName, AppError, JobError, JobKind, JobRecord, JobState,
    MemoryAnalysisView,
};
use kernellab_jobs::JobEngine;
use kernellab_services::{
    adapters::module05 as module05_adapter, memory_forensics::MemoryAnalysisRequest,
    ServiceRegistry,
};
use kernellab_store::Database;
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::commands::{persist_audit, persist_findings, persist_job};
use crate::errors::CommandError;
use crate::events::emit_analysis;
use crate::state::AppState;

#[tauri::command]
pub fn get_memory_result(state: State<'_, AppState>) -> Option<MemoryAnalysisView> {
    state.registry.memory.last()
}

#[tauri::command]
pub async fn start_memory_analysis(
    app: AppHandle,
    state: State<'_, AppState>,
    evidence_path: String,
    inventory_path: Option<String>,
    output_path: Option<String>,
) -> Result<JobRecord, CommandError> {
    if evidence_path.trim().is_empty() {
        return Err(CommandError::new(
            "invalid_input",
            "evidence path must not be empty",
        ));
    }

    let evidence = PathBuf::from(&evidence_path);
    if !evidence.is_file() {
        return Err(CommandError::from(AppError::NotFound(format!(
            "evidence file {}",
            evidence.display()
        ))));
    }

    let requested_output = resolve_requested_output(&state.reports_dir, output_path)?;

    let inventory_path = inventory_path
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    if let Some(path) = inventory_path.as_deref() {
        if !path.is_file() {
            return Err(CommandError::from(AppError::NotFound(format!(
                "driver inventory file {}",
                path.display()
            ))));
        }
    }

    let job = state
        .jobs
        .create(
            JobKind::MemoryAnalysis,
            Some(evidence.display().to_string()),
        )
        .await;

    if let Err(error) = persist_job(&state.store, &job) {
        let _ = state
            .jobs
            .fail(job.id, JobError::new("persistence", error.message.clone()))
            .await;
        return Err(error);
    }

    let output_path = requested_output.unwrap_or_else(|| {
        state
            .reports_dir
            .join(format!("memory-analysis-{}.json", job.id))
    });

    let request = MemoryAnalysisRequest {
        evidence_path: evidence,
        inventory_path,
        output_path: Some(output_path),
    };

    let queued = AnalysisEvent::new(job.id, AnalysisEventName::Queued)
        .with_state(JobState::Queued)
        .with_message("Memory analysis queued.");
    emit_analysis(&app, queued);

    let registry = state.registry.clone();
    let jobs = state.jobs.clone();
    let store = state.store.clone();
    let app_handle = app.clone();
    let job_id = job.id;

    tauri::async_runtime::spawn(async move {
        let result = run_memory_job(
            app_handle.clone(),
            registry.clone(),
            jobs.clone(),
            store.clone(),
            job_id,
            request,
        )
        .await;
        if let Err(error) = result {
            tracing::error!(job_id = %job_id, error = %error.message, "memory job runner failed");
            // Ensure unexpected setup/persistence errors leave a terminal failed
            // record instead of a job stuck in queued or running state.
            if let Ok(failed) = jobs
                .fail(
                    job_id,
                    JobError::new(error.code.clone(), error.message.clone()),
                )
                .await
            {
                if let Err(persist_error) = persist_job(&store, &failed) {
                    tracing::warn!(
                        job_id = %job_id,
                        error = %persist_error.message,
                        "failed to persist failed job state"
                    );
                }
                let failed_event = AnalysisEvent::new(job_id, AnalysisEventName::Failed)
                    .with_state(JobState::Failed)
                    .with_message(error.message);
                emit_analysis(&app_handle, failed_event);
            }
        }
    });

    Ok(job)
}

/// Resolves an optional analyst-supplied output path strictly inside the
/// application reports directory, rejecting absolute or `..` escapes.
fn resolve_requested_output(
    reports_dir: &Path,
    requested: Option<String>,
) -> Result<Option<PathBuf>, CommandError> {
    let Some(raw) = requested
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };

    let requested = PathBuf::from(raw);
    let candidate = if requested.is_absolute() {
        requested
    } else {
        reports_dir.join(requested)
    };
    let reports_root = normalize_path(reports_dir);
    let normalized = normalize_path(&candidate);
    if normalized == reports_root || !normalized.starts_with(&reports_root) {
        return Err(CommandError::new(
            "invalid_input",
            format!(
                "output path must stay inside the reports directory ({})",
                reports_dir.display()
            ),
        ));
    }
    Ok(Some(normalized))
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

async fn run_memory_job(
    app: AppHandle,
    registry: Arc<ServiceRegistry>,
    jobs: Arc<JobEngine>,
    store: Database,
    job_id: Uuid,
    request: MemoryAnalysisRequest,
) -> Result<(), CommandError> {
    let started = jobs.start(job_id).await?;
    persist_job(&store, &started)?;

    let started_event = AnalysisEvent::new(job_id, AnalysisEventName::Started)
        .with_state(JobState::Running)
        .with_message("Loading evidence.");
    emit_analysis(&app, started_event);

    let worker_registry = registry.clone();
    let progress_app = app.clone();

    let joined = tauri::async_runtime::spawn_blocking(move || {
        worker_registry
            .memory
            .analyze_blocking(&request, Some(job_id), |progress| {
                let event = AnalysisEvent::new(job_id, AnalysisEventName::Progress)
                    .with_state(JobState::Running)
                    .with_progress(module05_adapter::progress(progress));
                emit_analysis(&progress_app, event);
            })
    })
    .await
    .map_err(|error| CommandError::new("internal", format!("analysis task failed: {error}")))?;

    if jobs.is_cancelled(job_id).await {
        // The cancel command already emitted `analysis:cancelled` and persisted
        // the terminal job record.
        return Ok(());
    }

    match joined {
        Ok(view) => {
            let inserted = registry
                .findings
                .replace_for_job(job_id, view.findings.iter().cloned());

            if let Err(error) = persist_findings(&store, &view.findings) {
                tracing::warn!(job_id = %job_id, error = %error.message, "failed to persist findings");
            }

            for finding in view.findings.iter().take(500) {
                let event = AnalysisEvent::new(job_id, AnalysisEventName::Finding)
                    .with_state(JobState::Running)
                    .with_finding(finding.clone());
                emit_analysis(&app, event);
            }

            let completed = jobs
                .complete(job_id, Some(format!("memory:{}", view.case_id)))
                .await?;
            persist_job(&store, &completed)?;

            let audit = registry.audit.record(
                "memory.analyze",
                Some("local-analyst".to_string()),
                Some(format!(
                    "case={}; findings={}; score={}",
                    view.case_id, inserted, view.overall_score
                )),
            );
            persist_audit(&store, &audit);

            let completed_event = AnalysisEvent::new(job_id, AnalysisEventName::Completed)
                .with_state(JobState::Completed)
                .with_message(format!(
                    "Analysis complete: {inserted} findings, score {}.",
                    view.overall_score
                ));
            emit_analysis(&app, completed_event);
        }
        Err(error) => {
            let failed = jobs
                .fail(
                    job_id,
                    JobError::new(error.code().as_str(), error.to_string()),
                )
                .await?;
            persist_job(&store, &failed)?;

            let failed_event = AnalysisEvent::new(job_id, AnalysisEventName::Failed)
                .with_state(JobState::Failed)
                .with_message(error.to_string());
            emit_analysis(&app, failed_event);
        }
    }

    Ok(())
}
