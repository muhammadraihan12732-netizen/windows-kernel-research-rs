//! Report and provenance contracts.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::finding::FindingRecord;

/// Output format for a generated report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportFormat {
    Json,
    Html,
}

impl ReportFormat {
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Html => "html",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Html => "html",
        }
    }
}

/// Reproducibility information embedded in every report.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReportProvenance {
    pub tool_version: String,
    pub evidence_sha256: Option<String>,
    pub driver_inventory_sha256: Option<String>,
}

/// A generated forensic report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportRecord {
    pub id: Uuid,
    pub job_id: Option<Uuid>,
    pub case_id: String,
    pub format: ReportFormat,
    pub generated_at: DateTime<Utc>,
    pub overall_score: u32,
    pub score_interpretation: String,
    pub findings: Vec<FindingRecord>,
    pub provenance: ReportProvenance,
    pub disclaimer: String,
}

impl ReportRecord {
    pub const DISCLAIMER: &'static str = "Heuristic indicators for analyst review only. \
Not proof of compromise, malware, or vulnerability.";
}

/// Classification of an overall score.
pub fn score_interpretation(score: u32) -> &'static str {
    match score {
        0..=9 => "LOW_REVIEW_PRIORITY",
        10..=29 => "MODERATE_REVIEW_PRIORITY",
        30..=59 => "HIGH_REVIEW_PRIORITY",
        _ => "URGENT_MANUAL_REVIEW",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_interpretation_boundaries() {
        assert_eq!(score_interpretation(0), "LOW_REVIEW_PRIORITY");
        assert_eq!(score_interpretation(9), "LOW_REVIEW_PRIORITY");
        assert_eq!(score_interpretation(10), "MODERATE_REVIEW_PRIORITY");
        assert_eq!(score_interpretation(30), "HIGH_REVIEW_PRIORITY");
        assert_eq!(score_interpretation(100), "URGENT_MANUAL_REVIEW");
    }
}
