//! Adapter for the `driver-analyzer` crate.

use chrono::Utc;
use driver_analyzer::{
    DriverInventory, Finding as LegacyFinding, HostInfo as LegacyHost, Severity as LegacySeverity,
};
use kernellab_contracts::{
    DriverInventoryView, DriverView, FindingRecord, FindingSource, FindingStatus, HostView,
    Severity,
};
use uuid::Uuid;

pub fn host_view(host: &LegacyHost) -> HostView {
    HostView {
        computer_name: host.computer_name.clone(),
        os_caption: host.os_caption.clone(),
        os_version: host.os_version.clone(),
        os_build: host.os_build.clone(),
        architecture: host.architecture.clone(),
    }
}

pub fn inventory_view(inventory: &DriverInventory) -> DriverInventoryView {
    DriverInventoryView {
        schema_version: inventory.schema_version,
        collected_at_utc: inventory.collected_at_utc.clone(),
        host: host_view(&inventory.host),
        drivers: inventory
            .drivers
            .iter()
            .map(|driver| DriverView {
                name: driver.name.clone(),
                display_name: driver.display_name.clone(),
                state: driver.state.clone(),
                start_mode: driver.start_mode.clone(),
                path_name: driver.path_name.clone(),
                image_path: driver.image_path.clone(),
                image_exists: driver.image_exists,
                service_type: driver.service_type.clone(),
                started: driver.started,
                start_name: driver.start_name.clone(),
                error_control: driver.error_control.clone(),
                description: driver.description.clone(),
                sha256: driver.sha256.clone(),
                signature_status: driver.signature_status.clone(),
                signer_subject: driver.signer_subject.clone(),
                signer_thumbprint: driver.signer_thumbprint.clone(),
            })
            .collect(),
    }
}

pub fn map_severity(severity: LegacySeverity) -> Severity {
    match severity {
        LegacySeverity::Info => Severity::Info,
        LegacySeverity::Low => Severity::Low,
        LegacySeverity::Medium => Severity::Medium,
        LegacySeverity::High => Severity::High,
    }
}

/// Converts a legacy finding into the unified finding record.
pub fn finding_record(
    finding: LegacyFinding,
    source: FindingSource,
    job_id: Option<Uuid>,
) -> FindingRecord {
    FindingRecord {
        id: Uuid::new_v4(),
        job_id,
        rule_id: finding.rule_id,
        title: finding.title,
        severity: map_severity(finding.severity),
        confidence: 50,
        description: finding.description,
        evidence: finding.evidence,
        recommendation: finding.recommendation,
        related_pid: None,
        related_driver: finding.driver_name,
        source,
        status: FindingStatus::Open,
        created_at: Utc::now(),
    }
}

pub fn findings(
    findings: Vec<LegacyFinding>,
    source: FindingSource,
    job_id: Option<Uuid>,
) -> Vec<FindingRecord> {
    findings
        .into_iter()
        .map(|finding| finding_record(finding, source, job_id))
        .collect()
}
