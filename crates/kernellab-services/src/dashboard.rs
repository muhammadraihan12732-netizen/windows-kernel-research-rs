//! Dashboard aggregation.

use kernellab_contracts::{
    DashboardSnapshot, FindingRecord, FindingStatus, SeverityCounts, SystemHealth,
};

/// Builds the dashboard payload from current in-memory state.
#[allow(clippy::too_many_arguments)]
pub fn snapshot(
    findings: &[FindingRecord],
    running_jobs: usize,
    completed_jobs: usize,
    failed_jobs: usize,
    driver_count: usize,
    evidence_count: usize,
    last_inventory_at: Option<String>,
    last_analysis_at: Option<String>,
) -> DashboardSnapshot {
    let severity = SeverityCounts::from_findings(findings);
    let open_findings = findings
        .iter()
        .filter(|finding| finding.status == FindingStatus::Open)
        .count();

    let mut recent: Vec<FindingRecord> = findings.to_vec();
    recent.sort_by(|left, right| {
        right
            .severity
            .cmp(&left.severity)
            .then_with(|| right.created_at.cmp(&left.created_at))
    });
    recent.truncate(8);

    DashboardSnapshot {
        total_findings: severity.total,
        open_findings,
        severity,
        driver_count,
        evidence_count,
        running_jobs,
        completed_jobs,
        failed_jobs,
        recent_findings: recent,
        health: SystemHealth::read_only_ok(),
        last_inventory_at,
        last_analysis_at,
    }
}
