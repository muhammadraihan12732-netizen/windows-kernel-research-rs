//! Job lifecycle model shared by the engine, services, and frontend.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Lifecycle state of an analysis job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl JobState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// Kind of work performed by a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    DriverInventory,
    DriverIntegrity,
    MemoryAnalysis,
    EvidenceImport,
    ReportGeneration,
    IoctlAnalysis,
}

impl JobKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DriverInventory => "driver_inventory",
            Self::DriverIntegrity => "driver_integrity",
            Self::MemoryAnalysis => "memory_analysis",
            Self::EvidenceImport => "evidence_import",
            Self::ReportGeneration => "report_generation",
            Self::IoctlAnalysis => "ioctl_analysis",
        }
    }
}

/// Progress snapshot for a running job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobProgress {
    /// 0..=100. Values above 100 are clamped by the engine.
    pub percent: u8,
    pub stage: String,
    pub message: Option<String>,
}

impl JobProgress {
    pub fn queued() -> Self {
        Self {
            percent: 0,
            stage: "queued".to_string(),
            message: None,
        }
    }

    pub fn running(stage: impl Into<String>) -> Self {
        Self {
            percent: 0,
            stage: stage.into(),
            message: None,
        }
    }

    pub fn at(percent: u8, stage: impl Into<String>) -> Self {
        Self {
            percent: percent.min(100),
            stage: stage.into(),
            message: None,
        }
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

/// Structured failure information.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobError {
    pub code: String,
    pub message: String,
}

impl JobError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

/// Full job record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: Uuid,
    pub kind: JobKind,
    pub state: JobState,
    pub progress: JobProgress,
    pub cancellation_requested: bool,
    pub request_summary: Option<String>,
    pub output_reference: Option<String>,
    pub error: Option<JobError>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl JobRecord {
    pub fn new(kind: JobKind, request_summary: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            kind,
            state: JobState::Queued,
            progress: JobProgress::queued(),
            cancellation_requested: false,
            request_summary,
            output_reference: None,
            error: None,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
        }
    }

    pub fn is_terminal(&self) -> bool {
        self.state.is_terminal()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_percent_is_clamped() {
        assert_eq!(JobProgress::at(120, "stage").percent, 100);
        assert_eq!(JobProgress::at(42, "stage").percent, 42);
    }

    #[test]
    fn new_job_starts_queued() {
        let job = JobRecord::new(JobKind::MemoryAnalysis, Some("evidence.json".into()));

        assert_eq!(job.state, JobState::Queued);
        assert!(!job.is_terminal());
        assert!(job.started_at.is_none());
    }

    #[test]
    fn terminal_states_are_recognized() {
        assert!(JobState::Completed.is_terminal());
        assert!(JobState::Failed.is_terminal());
        assert!(JobState::Cancelled.is_terminal());
        assert!(!JobState::Running.is_terminal());
    }
}
