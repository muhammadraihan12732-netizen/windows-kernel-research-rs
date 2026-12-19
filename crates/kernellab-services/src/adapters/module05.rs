//! Adapter for `module-05-memory-forensics`.

use chrono::Utc;
use kernellab_contracts::{
    EvidenceSummary, FindingRecord, FindingSource, FindingStatus, JobProgress, MemoryAnalysisView,
    Severity,
};
use module_05_memory_forensics::analysis::AnalysisProgress;
use module_05_memory_forensics::models::{AnalysisReport, Finding, Severity as LegacySeverity};
use uuid::Uuid;

pub fn map_severity(severity: &LegacySeverity) -> Severity {
    match severity {
        LegacySeverity::Critical => Severity::Critical,
        LegacySeverity::High => Severity::High,
        LegacySeverity::Medium => Severity::Medium,
        LegacySeverity::Low => Severity::Low,
        LegacySeverity::Informational => Severity::Info,
    }
}

pub fn finding_record(finding: &Finding, job_id: Option<Uuid>) -> FindingRecord {
    FindingRecord {
        id: Uuid::new_v4(),
        job_id,
        rule_id: finding.rule_id.clone(),
        title: finding.title.clone(),
        severity: map_severity(&finding.severity),
        confidence: finding.confidence.min(100),
        description: finding.description.clone(),
        evidence: finding.evidence.clone(),
        recommendation: finding.recommendation.clone(),
        related_pid: finding.related_pid,
        related_driver: finding.related_driver.clone(),
        source: FindingSource::MemoryForensics,
        status: FindingStatus::Open,
        created_at: Utc::now(),
    }
}

pub fn summary(summary: &module_05_memory_forensics::models::EvidenceSummary) -> EvidenceSummary {
    EvidenceSummary {
        process_count: summary.process_count,
        scanned_process_count: summary.scanned_process_count,
        kernel_module_count: summary.kernel_module_count,
        driver_count: summary.driver_count,
        network_connection_count: summary.network_connection_count,
        finding_count: summary.finding_count,
    }
}

pub fn analysis_view(report: &AnalysisReport, job_id: Option<Uuid>) -> MemoryAnalysisView {
    MemoryAnalysisView {
        case_id: report.case_id.clone(),
        generated_at: report.generated_at.clone(),
        evidence_sha256: report.evidence_sha256.clone(),
        driver_inventory_sha256: report.driver_inventory_sha256.clone(),
        summary: summary(&report.evidence_summary),
        findings: report
            .findings
            .iter()
            .map(|finding| finding_record(finding, job_id))
            .collect(),
        overall_score: report.overall_score,
        score_interpretation: report.score_interpretation.clone(),
    }
}

/// Maps a legacy stage callback into a unified job progress snapshot.
pub fn progress(progress: &AnalysisProgress) -> JobProgress {
    let percent = if progress.total_steps == 0 {
        0
    } else {
        ((progress.step.saturating_mul(100)) / progress.total_steps).min(100) as u8
    };

    let stage = format!("{:?}", progress.stage);

    JobProgress {
        percent,
        stage,
        message: progress.message.clone(),
    }
}
