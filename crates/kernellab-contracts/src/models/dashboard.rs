//! Dashboard aggregate contract.

use serde::{Deserialize, Serialize};

use super::finding::{FindingRecord, SeverityCounts};

/// Overall platform health indicator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemHealth {
    pub status: String,
    pub message: String,
    pub read_only: bool,
}

impl SystemHealth {
    pub fn read_only_ok() -> Self {
        Self {
            status: "ok".to_string(),
            message: "Read-only analysis mode is active.".to_string(),
            read_only: true,
        }
    }
}

/// Single payload powering the dashboard page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DashboardSnapshot {
    pub total_findings: usize,
    pub open_findings: usize,
    pub severity: SeverityCounts,
    pub driver_count: usize,
    pub evidence_count: usize,
    pub running_jobs: usize,
    pub completed_jobs: usize,
    pub failed_jobs: usize,
    pub recent_findings: Vec<FindingRecord>,
    pub health: SystemHealth,
    pub last_inventory_at: Option<String>,
    pub last_analysis_at: Option<String>,
}
