//! Memory forensics result contract.

use serde::{Deserialize, Serialize};

use super::evidence::EvidenceSummary;
use super::finding::FindingRecord;

/// Normalized memory analysis output returned to the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryAnalysisView {
    pub case_id: String,
    pub generated_at: String,
    pub evidence_sha256: Option<String>,
    pub driver_inventory_sha256: Option<String>,
    pub summary: EvidenceSummary,
    pub findings: Vec<FindingRecord>,
    pub overall_score: u32,
    pub score_interpretation: String,
}
