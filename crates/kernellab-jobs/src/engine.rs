//! In-memory job engine with lifecycle transitions and cancellation.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::Utc;
use kernellab_contracts::{AppError, JobError, JobKind, JobProgress, JobRecord, JobState};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::cancel::CancellationFlag;

/// Thread-safe job registry.
///
/// The engine is intentionally storage-agnostic. `kernellab-store` persists
/// snapshots of [`JobRecord`] for history, while the engine owns live state.
#[derive(Default)]
pub struct JobEngine {
    jobs: RwLock<HashMap<Uuid, JobRecord>>,
    cancellations: RwLock<HashMap<Uuid, Arc<CancellationFlag>>>,
}

impl JobEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a queued job and returns its record.
    pub async fn create(&self, kind: JobKind, request_summary: Option<String>) -> JobRecord {
        let job = JobRecord::new(kind, request_summary);
        self.jobs.write().await.insert(job.id, job.clone());
        self.cancellations
            .write()
            .await
            .insert(job.id, Arc::new(CancellationFlag::new()));
        tracing::debug!(job_id = %job.id, kind = kind.as_str(), "job queued");
        job
    }

    pub async fn get(&self, id: Uuid) -> Option<JobRecord> {
        self.jobs.read().await.get(&id).cloned()
    }

    pub async fn require(&self, id: Uuid) -> Result<JobRecord, AppError> {
        self.get(id)
            .await
            .ok_or_else(|| AppError::NotFound(format!("job {id}")))
    }

    /// Lists jobs, newest first.
    pub async fn list(&self, limit: usize) -> Vec<JobRecord> {
        let mut jobs: Vec<JobRecord> = self.jobs.read().await.values().cloned().collect();
        jobs.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| right.id.to_string().cmp(&left.id.to_string()))
        });
        if limit > 0 && jobs.len() > limit {
            jobs.truncate(limit);
        }
        jobs
    }

    /// Returns the cancellation flag for a job so worker code can poll it.
    pub async fn cancellation_flag(&self, id: Uuid) -> Result<Arc<CancellationFlag>, AppError> {
        self.cancellations
            .read()
            .await
            .get(&id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("job {id}")))
    }

    pub async fn is_cancelled(&self, id: Uuid) -> bool {
        self.cancellations
            .read()
            .await
            .get(&id)
            .map(|flag| flag.is_cancelled())
            .unwrap_or(false)
    }

    /// Transitions a queued job to running.
    pub async fn start(&self, id: Uuid) -> Result<JobRecord, AppError> {
        self.transition(id, |job| {
            if job.state != JobState::Queued {
                return Err(invalid_transition(job, "start"));
            }
            job.state = JobState::Running;
            job.started_at = Some(Utc::now());
            job.progress = JobProgress::running("running");
            Ok(())
        })
        .await
    }

    /// Updates progress for a running job.
    pub async fn report_progress(
        &self,
        id: Uuid,
        progress: JobProgress,
    ) -> Result<JobRecord, AppError> {
        if self.is_cancelled(id).await {
            return Err(AppError::Cancelled);
        }
        self.transition(id, move |job| {
            if job.state != JobState::Running {
                return Err(invalid_transition(job, "report progress"));
            }
            job.progress = JobProgress {
                percent: progress.percent.min(100),
                stage: progress.stage,
                message: progress.message,
            };
            Ok(())
        })
        .await
    }

    /// Marks a running job as completed.
    pub async fn complete(
        &self,
        id: Uuid,
        output_reference: Option<String>,
    ) -> Result<JobRecord, AppError> {
        self.transition(id, move |job| {
            if job.state != JobState::Running {
                return Err(invalid_transition(job, "complete"));
            }
            job.state = JobState::Completed;
            job.progress.percent = 100;
            job.progress.stage = "completed".to_string();
            job.progress.message = None;
            job.output_reference = output_reference;
            job.completed_at = Some(Utc::now());
            Ok(())
        })
        .await
    }

    /// Marks a job as failed.
    pub async fn fail(&self, id: Uuid, error: JobError) -> Result<JobRecord, AppError> {
        self.transition(id, move |job| {
            if job.state.is_terminal() {
                return Err(invalid_transition(job, "fail"));
            }
            job.state = JobState::Failed;
            job.progress.stage = "failed".to_string();
            job.error = Some(error);
            job.completed_at = Some(Utc::now());
            Ok(())
        })
        .await
    }

    /// Requests cancellation and marks the job cancelled.
    pub async fn cancel(&self, id: Uuid) -> Result<JobRecord, AppError> {
        if let Some(flag) = self.cancellations.read().await.get(&id) {
            flag.cancel();
        }
        self.transition(id, |job| {
            if job.state.is_terminal() {
                return Err(invalid_transition(job, "cancel"));
            }
            job.cancellation_requested = true;
            job.state = JobState::Cancelled;
            job.progress.stage = "cancelled".to_string();
            job.completed_at = Some(Utc::now());
            Ok(())
        })
        .await
    }

    async fn transition<F>(&self, id: Uuid, apply: F) -> Result<JobRecord, AppError>
    where
        F: FnOnce(&mut JobRecord) -> Result<(), AppError>,
    {
        let mut jobs = self.jobs.write().await;
        let job = jobs
            .get_mut(&id)
            .ok_or_else(|| AppError::NotFound(format!("job {id}")))?;
        apply(job)?;
        Ok(job.clone())
    }
}

fn invalid_transition(job: &JobRecord, operation: &str) -> AppError {
    AppError::InvalidInput(format!(
        "cannot {operation} job {} in state {}",
        job.id,
        job.state.as_str()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn queued_job(engine: &JobEngine) -> JobRecord {
        engine
            .create(JobKind::MemoryAnalysis, Some("evidence.json".to_string()))
            .await
    }

    #[tokio::test]
    async fn lifecycle_queued_running_completed() {
        let engine = JobEngine::new();
        let job = queued_job(&engine).await;
        assert_eq!(job.state, JobState::Queued);

        let job = engine.start(job.id).await.unwrap();
        assert_eq!(job.state, JobState::Running);
        assert!(job.started_at.is_some());

        let job = engine
            .report_progress(job.id, JobProgress::at(40, "detect"))
            .await
            .unwrap();
        assert_eq!(job.progress.percent, 40);

        let job = engine
            .complete(job.id, Some("report.json".to_string()))
            .await
            .unwrap();
        assert_eq!(job.state, JobState::Completed);
        assert_eq!(job.progress.percent, 100);
        assert!(job.completed_at.is_some());
    }

    #[tokio::test]
    async fn cannot_complete_before_start() {
        let engine = JobEngine::new();
        let job = queued_job(&engine).await;

        let error = engine.complete(job.id, None).await.unwrap_err();

        assert!(matches!(error, AppError::InvalidInput(_)));
    }

    #[tokio::test]
    async fn progress_is_clamped_to_one_hundred() {
        let engine = JobEngine::new();
        let job = queued_job(&engine).await;
        engine.start(job.id).await.unwrap();

        let job = engine
            .report_progress(job.id, JobProgress::at(150, "stage"))
            .await
            .unwrap();

        assert_eq!(job.progress.percent, 100);
    }

    #[tokio::test]
    async fn cancel_sets_flag_and_terminal_state() {
        let engine = JobEngine::new();
        let job = queued_job(&engine).await;
        engine.start(job.id).await.unwrap();

        let job = engine.cancel(job.id).await.unwrap();

        assert_eq!(job.state, JobState::Cancelled);
        assert!(job.cancellation_requested);
        assert!(engine.is_cancelled(job.id).await);
        assert!(engine
            .report_progress(job.id, JobProgress::at(10, "stage"))
            .await
            .is_err());
    }

    #[tokio::test]
    async fn failure_records_structured_error() {
        let engine = JobEngine::new();
        let job = queued_job(&engine).await;
        engine.start(job.id).await.unwrap();

        let job = engine
            .fail(job.id, JobError::new("analysis", "invalid evidence"))
            .await
            .unwrap();

        assert_eq!(job.state, JobState::Failed);
        assert_eq!(job.error.as_ref().unwrap().code, "analysis");
    }

    #[tokio::test]
    async fn list_returns_newest_first_and_respects_limit() {
        let engine = JobEngine::new();
        let first = queued_job(&engine).await;
        let second = queued_job(&engine).await;

        let jobs = engine.list(1).await;

        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].id, second.id);
        assert!(first.id != second.id);
    }

    #[tokio::test]
    async fn unknown_job_is_not_found() {
        let engine = JobEngine::new();
        let error = engine.start(Uuid::new_v4()).await.unwrap_err();

        assert!(matches!(error, AppError::NotFound(_)));
    }
}
