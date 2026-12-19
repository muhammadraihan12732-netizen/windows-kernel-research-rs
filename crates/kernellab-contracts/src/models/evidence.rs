//! Evidence metadata and summary contracts.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Metadata captured when evidence is imported.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceMetadata {
    pub id: Uuid,
    pub case_id: String,
    pub source_file: String,
    pub operating_system: String,
    pub acquisition_time: Option<String>,
    pub analysis_tool: String,
    pub analysis_version: String,
    pub notes: Option<String>,
    /// SHA-256 of the imported file as read from disk.
    pub sha256: String,
    pub size_bytes: u64,
    pub imported_at: DateTime<Utc>,
}

/// Counts extracted from an imported evidence file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceSummary {
    pub process_count: usize,
    pub scanned_process_count: usize,
    pub kernel_module_count: usize,
    pub driver_count: usize,
    pub network_connection_count: usize,
    pub finding_count: usize,
}

/// Outcome of validating an evidence file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceValidation {
    Valid,
    Warning,
    Rejected,
}

impl EvidenceValidation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Warning => "warning",
            Self::Rejected => "rejected",
        }
    }
}
