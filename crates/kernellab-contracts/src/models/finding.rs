//! Unified finding model.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::severity::Severity;

/// Analyst workflow state for a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    Open,
    Acknowledged,
    Dismissed,
    Resolved,
}

impl FindingStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Acknowledged => "acknowledged",
            Self::Dismissed => "dismissed",
            Self::Resolved => "resolved",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "open" => Some(Self::Open),
            "acknowledged" | "ack" => Some(Self::Acknowledged),
            "dismissed" => Some(Self::Dismissed),
            "resolved" => Some(Self::Resolved),
            _ => None,
        }
    }
}

/// Module that produced a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSource {
    Ioctl,
    DriverInventory,
    DriverIntegrity,
    MemoryForensics,
    Evidence,
}

impl FindingSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ioctl => "ioctl",
            Self::DriverInventory => "driver_inventory",
            Self::DriverIntegrity => "driver_integrity",
            Self::MemoryForensics => "memory_forensics",
            Self::Evidence => "evidence",
        }
    }
}

/// A single, module-independent finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingRecord {
    pub id: Uuid,
    pub job_id: Option<Uuid>,
    pub rule_id: String,
    pub title: String,
    pub severity: Severity,
    /// 0..=100 analyst confidence supplied by the source module.
    pub confidence: u8,
    pub description: String,
    #[serde(default)]
    pub evidence: Vec<String>,
    #[serde(default)]
    pub recommendation: String,
    pub related_pid: Option<u64>,
    pub related_driver: Option<String>,
    pub source: FindingSource,
    pub status: FindingStatus,
    pub created_at: DateTime<Utc>,
}

impl FindingRecord {
    pub fn new(
        rule_id: impl Into<String>,
        title: impl Into<String>,
        severity: Severity,
        source: FindingSource,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            job_id: None,
            rule_id: rule_id.into(),
            title: title.into(),
            severity,
            confidence: 50,
            description: String::new(),
            evidence: Vec::new(),
            recommendation: String::new(),
            related_pid: None,
            related_driver: None,
            source,
            status: FindingStatus::Open,
            created_at: Utc::now(),
        }
    }

    /// Combined score contribution, matching the Module 05 scoring shape.
    pub fn score_contribution(&self) -> u32 {
        let confidence = u32::from(self.confidence.min(100));
        self.severity.weight().saturating_mul(confidence) / 100
    }
}

/// Aggregate counts used by the dashboard.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeverityCounts {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub info: usize,
    pub total: usize,
}

impl SeverityCounts {
    pub fn from_findings(findings: &[FindingRecord]) -> Self {
        let mut counts = Self {
            total: findings.len(),
            ..Self::default()
        };

        for finding in findings {
            match finding.severity {
                Severity::Critical => counts.critical += 1,
                Severity::High => counts.high += 1,
                Severity::Medium => counts.medium += 1,
                Severity::Low => counts.low += 1,
                Severity::Info => counts.info += 1,
            }
        }

        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_parsing_is_case_insensitive() {
        assert_eq!(
            FindingStatus::parse("  RESOLVED "),
            Some(FindingStatus::Resolved)
        );
        assert_eq!(FindingStatus::parse("unknown"), None);
    }

    #[test]
    fn new_finding_defaults_to_open() {
        let finding = FindingRecord::new("TEST-001", "Test", Severity::Low, FindingSource::Ioctl);

        assert_eq!(finding.status, FindingStatus::Open);
        assert_eq!(finding.confidence, 50);
        assert!(finding.job_id.is_none());
    }

    #[test]
    fn score_contribution_uses_weight_and_confidence() {
        let mut finding =
            FindingRecord::new("TEST-002", "Test", Severity::High, FindingSource::Ioctl);
        finding.confidence = 80;

        assert_eq!(finding.score_contribution(), 20);
    }

    #[test]
    fn severity_counts_aggregate() {
        let findings = vec![
            FindingRecord::new("A", "A", Severity::High, FindingSource::Ioctl),
            FindingRecord::new("B", "B", Severity::High, FindingSource::Ioctl),
            FindingRecord::new("C", "C", Severity::Info, FindingSource::Ioctl),
        ];

        let counts = SeverityCounts::from_findings(&findings);

        assert_eq!(counts.total, 3);
        assert_eq!(counts.high, 2);
        assert_eq!(counts.info, 1);
    }
}
