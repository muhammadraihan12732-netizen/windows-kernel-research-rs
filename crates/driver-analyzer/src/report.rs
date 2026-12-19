//! JSON report generator.

use crate::models::{AnalysisReport, DriverInventory, Finding, FindingSummary};

use chrono::Utc;

use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;

pub fn build_report(
    current: &DriverInventory,
    baseline: Option<&DriverInventory>,
    findings: Vec<Finding>,
) -> AnalysisReport {
    let summary = FindingSummary::from_findings(&findings);

    AnalysisReport {
        schema_version: 1,
        generated_at_utc: Utc::now().to_rfc3339(),

        host: current.host.clone(),

        baseline_collected_at_utc: baseline.map(|item| item.collected_at_utc.clone()),

        inventory_count: current.driver_count(),

        findings,
        summary,
    }
}

/// Menulis report ke JSON.
pub fn save_report(path: &Path, report: &AnalysisReport) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let json = serde_json::to_vec_pretty(report)?;

    fs::write(path, json)?;

    Ok(())
}

/// Membaca kembali report untuk validasi.
pub fn load_report(path: &Path) -> Result<AnalysisReport, Box<dyn Error>> {
    let data = fs::read(path)?;

    let report = serde_json::from_slice(&data)?;

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::models::{DriverInventory, HostInfo, Severity};

    #[test]
    fn report_summary_is_calculated() {
        let inventory = DriverInventory::new(
            "2026-12-14T00:00:00Z".to_string(),
            HostInfo {
                computer_name: "LAB-PC".to_string(),
                os_caption: "Windows Test".to_string(),
                os_version: "10.0".to_string(),
                os_build: "00000".to_string(),
                architecture: "64-bit".to_string(),
            },
            vec![],
        );

        let findings = vec![Finding {
            rule_id: "TEST-001".into(),
            severity: Severity::Low,
            driver_name: None,
            title: "Test".into(),
            description: "Test finding".into(),
            evidence: vec![],
            recommendation: "Review".into(),
        }];

        let report = build_report(&inventory, None, findings);

        assert_eq!(report.summary.total, 1);
        assert_eq!(report.summary.low, 1);
        assert_eq!(report.inventory_count, 0);
    }

    #[test]
    fn report_can_be_serialized() {
        let inventory = DriverInventory::new(
            "2026-12-14T00:00:00Z".to_string(),
            HostInfo {
                computer_name: "LAB-PC".to_string(),
                os_caption: "Windows Test".to_string(),
                os_version: "10.0".to_string(),
                os_build: "00000".to_string(),
                architecture: "64-bit".to_string(),
            },
            vec![],
        );

        let report = build_report(&inventory, None, vec![]);

        let json = serde_json::to_string_pretty(&report).unwrap();

        assert!(json.contains("inventory_count"));
        assert!(json.contains("findings"));
        assert!(json.contains("summary"));
    }
}
