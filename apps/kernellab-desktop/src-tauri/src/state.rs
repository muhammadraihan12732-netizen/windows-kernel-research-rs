//! Tauri application state.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use chrono::Utc;
use kernellab_contracts::{JobError, JobState};
use kernellab_jobs::JobEngine;
use kernellab_services::ServiceRegistry;
use kernellab_store::{
    repositories::{
        audit as audit_repo, evidence as evidence_repo, findings as finding_repo, jobs as job_repo,
        reports as report_repo, settings as settings_repo,
    },
    Database,
};

const HYDRATED_AUDIT_LIMIT: usize = 2_000;

/// Long-lived state managed by Tauri.
pub struct AppState {
    pub registry: Arc<ServiceRegistry>,
    pub jobs: Arc<JobEngine>,
    pub store: Database,
    pub reports_dir: PathBuf,
    pub settings_file: PathBuf,
}

impl AppState {
    /// Builds state rooted in the platform application data directory.
    pub fn new(data_dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&data_dir).map_err(|error| {
            format!(
                "could not create application data directory {}: {error}",
                data_dir.display()
            )
        })?;

        let settings_file = data_dir.join("kernellab-settings.json");
        let reports_dir = data_dir.join("reports");
        fs::create_dir_all(&reports_dir).map_err(|error| {
            format!(
                "could not create reports directory {}: {error}",
                reports_dir.display()
            )
        })?;

        let store = Database::open(data_dir.join("kernellab.sqlite"))
            .map_err(|error| format!("could not open local database: {error}"))?;

        let registry = ServiceRegistry::new(Some(settings_file.clone()));
        hydrate_from_store(&store, &registry, &settings_file)?;

        Ok(Self {
            registry: Arc::new(registry),
            jobs: Arc::new(JobEngine::new()),
            store,
            reports_dir,
            settings_file,
        })
    }
}

/// Restores persisted metadata into the in-memory services and marks jobs
/// that were interrupted by a previous shutdown as failed terminal records.
fn hydrate_from_store(
    store: &Database,
    registry: &ServiceRegistry,
    settings_file: &std::path::Path,
) -> Result<(), String> {
    let connection = store
        .connect()
        .map_err(|error| format!("could not open local database for hydration: {error}"))?;

    if !settings_file.exists() {
        match settings_repo::load(&connection) {
            Ok(Some(stored)) => {
                if let Err(error) = registry.settings.update(stored) {
                    tracing::warn!(%error, "failed to restore persisted settings");
                }
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, "failed to read persisted settings"),
        }
    }

    match finding_repo::list(&connection, 0) {
        Ok(findings) => {
            registry.findings.replace_all(findings);
        }
        Err(error) => tracing::warn!(%error, "failed to restore persisted findings"),
    }

    match evidence_repo::list(&connection, 0) {
        Ok(items) => registry.evidence.hydrate(items),
        Err(error) => tracing::warn!(%error, "failed to restore persisted evidence metadata"),
    }

    match report_repo::list(&connection, 0) {
        Ok(reports) => registry.reports.hydrate(reports),
        Err(error) => tracing::warn!(%error, "failed to restore persisted reports"),
    }

    match audit_repo::list(&connection, HYDRATED_AUDIT_LIMIT) {
        Ok(events) => registry.audit.hydrate(events),
        Err(error) => tracing::warn!(%error, "failed to restore persisted audit events"),
    }

    match job_repo::list(&connection, 0) {
        Ok(jobs) => {
            let mut recovered = 0usize;
            for mut job in jobs {
                if job.is_terminal() {
                    continue;
                }
                job.state = JobState::Failed;
                job.progress.stage = "failed".to_string();
                job.progress.message = Some("Interrupted by application restart.".to_string());
                job.error = Some(JobError::new(
                    "interrupted",
                    "Job did not finish before the application closed.",
                ));
                job.completed_at = Some(Utc::now());
                if let Err(error) = job_repo::upsert(&connection, &job) {
                    tracing::warn!(job_id = %job.id, %error, "failed to persist recovered job");
                } else {
                    recovered += 1;
                }
            }
            if recovered > 0 {
                let event = registry.audit.record(
                    "jobs.recover",
                    Some("system".to_string()),
                    Some(format!("interrupted_jobs={recovered}")),
                );
                if let Err(error) = audit_repo::insert(&connection, &event) {
                    tracing::warn!(%error, "failed to persist recovery audit event");
                }
            }
        }
        Err(error) => tracing::warn!(%error, "failed to restore persisted jobs"),
    }

    Ok(())
}
