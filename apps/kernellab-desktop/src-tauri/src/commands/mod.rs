//! Tauri command surface.

pub mod audit;
pub mod dashboard;
pub mod drivers;
pub mod evidence;
pub mod findings;
pub mod integrity;
pub mod ioctl;
pub mod jobs;
pub mod memory;
pub mod reports;
pub mod settings;

use kernellab_contracts::{AuditEvent, FindingRecord, FindingSource, JobRecord};
use kernellab_store::{
    repositories::{audit as audit_repo, findings as finding_repo, jobs as job_repo},
    Database,
};
use uuid::Uuid;

use crate::errors::CommandError;

pub(crate) fn persist_findings(
    store: &Database,
    findings: &[FindingRecord],
) -> Result<(), CommandError> {
    if findings.is_empty() {
        return Ok(());
    }
    let mut connection = store.connect()?;
    finding_repo::upsert_many(&mut connection, findings)?;
    Ok(())
}

/// Replaces all persisted findings for a source (including removing stale rows
/// when a refreshed analysis produces no findings).
pub(crate) fn persist_findings_for_source(
    store: &Database,
    source: FindingSource,
    findings: &[FindingRecord],
) -> Result<(), CommandError> {
    let mut connection = store.connect()?;
    finding_repo::replace_for_source(&mut connection, source.as_str(), findings)?;
    Ok(())
}

pub(crate) fn persist_job(store: &Database, job: &JobRecord) -> Result<(), CommandError> {
    let connection = store.connect()?;
    job_repo::upsert(&connection, job)?;
    Ok(())
}

pub(crate) fn persist_audit(store: &Database, event: &AuditEvent) {
    match store.connect() {
        Ok(connection) => {
            if let Err(error) = audit_repo::insert(&connection, event) {
                tracing::warn!(%error, "failed to persist audit event");
            }
        }
        Err(error) => tracing::warn!(%error, "failed to open database for audit event"),
    }
}

pub(crate) fn parse_uuid(value: &str, label: &str) -> Result<Uuid, CommandError> {
    Uuid::parse_str(value.trim())
        .map_err(|_| CommandError::new("invalid_input", format!("invalid {label} id: {value}")))
}
