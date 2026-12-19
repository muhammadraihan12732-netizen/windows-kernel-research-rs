use crate::models::IntegrityReport;
use chrono::Utc;
use driver_analyzer::{DriverInventory, Finding, FindingSummary};
use std::error::Error;
use std::fs;
use std::path::Path;

pub fn build_report(inventory: DriverInventory, findings: Vec<Finding>) -> IntegrityReport {
    let summary = FindingSummary::from_findings(&findings);

    IntegrityReport {
        schema_version: 1,
        generated_at_utc: Utc::now().to_rfc3339(),
        inventory,
        findings,
        summary,
    }
}

pub fn save_report(path: &Path, report: &IntegrityReport) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let json = serde_json::to_vec_pretty(report)?;
    fs::write(path, json)?;
    Ok(())
}
