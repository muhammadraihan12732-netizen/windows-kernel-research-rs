use crate::models::{AnalysisReport, EvidenceSummary, Finding, ForensicEvidence};
use crate::scoring::{calculate_score, score_interpretation};
use anyhow::{Context, Result};
use chrono::Utc;
use std::fs;
use std::path::Path;

pub fn build_report(evidence: &ForensicEvidence, findings: Vec<Finding>) -> AnalysisReport {
    build_report_with_provenance(evidence, findings, None, None)
}

pub fn build_report_with_provenance(
    evidence: &ForensicEvidence,
    findings: Vec<Finding>,
    evidence_sha256: Option<String>,
    driver_inventory_sha256: Option<String>,
) -> AnalysisReport {
    let summary = EvidenceSummary {
        process_count: evidence.processes.len(),
        scanned_process_count: evidence.scanned_processes.len(),
        kernel_module_count: evidence.kernel_modules.len(),
        driver_count: evidence.drivers.len(),
        network_connection_count: evidence.network_connections.len(),
        finding_count: findings.len(),
    };
    let score = calculate_score(&findings);

    AnalysisReport {
        schema_version: 1,
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        case_id: evidence.metadata.case_id.clone(),
        generated_at: Utc::now().to_rfc3339(),
        evidence_sha256,
        driver_inventory_sha256,
        evidence_summary: summary,
        findings,
        overall_score: score,
        score_interpretation: score_interpretation(score).to_string(),
    }
}

pub fn save_report<P: AsRef<Path>>(report: &AnalysisReport, path: P) -> Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Gagal membuat folder {}", parent.display()))?;
        }
    }

    let json = serde_json::to_vec_pretty(report).context("Gagal membuat JSON laporan")?;
    fs::write(path, json).with_context(|| format!("Gagal menyimpan laporan {}", path.display()))?;
    Ok(())
}
