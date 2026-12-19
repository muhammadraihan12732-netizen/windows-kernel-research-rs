//! Typed, versionable analysis events.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::{FindingRecord, JobProgress, JobState};

/// Canonical event names emitted by the backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnalysisEventName {
    #[serde(rename = "analysis:queued")]
    Queued,
    #[serde(rename = "analysis:started")]
    Started,
    #[serde(rename = "analysis:progress")]
    Progress,
    #[serde(rename = "analysis:finding")]
    Finding,
    #[serde(rename = "analysis:completed")]
    Completed,
    #[serde(rename = "analysis:failed")]
    Failed,
    #[serde(rename = "analysis:cancelled")]
    Cancelled,
}

impl AnalysisEventName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "analysis:queued",
            Self::Started => "analysis:started",
            Self::Progress => "analysis:progress",
            Self::Finding => "analysis:finding",
            Self::Completed => "analysis:completed",
            Self::Failed => "analysis:failed",
            Self::Cancelled => "analysis:cancelled",
        }
    }
}

/// Version of the event payload schema.
pub const ANALYSIS_EVENT_VERSION: u8 = 1;

/// A single analysis event.
///
/// The same struct is used for every event name; only the relevant optional
/// fields are populated. `version` allows the frontend to reject payloads it
/// does not understand.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisEvent {
    pub version: u8,
    pub job_id: Uuid,
    pub event: AnalysisEventName,
    pub state: Option<JobState>,
    pub progress: Option<JobProgress>,
    pub message: Option<String>,
    pub finding: Option<FindingRecord>,
}

impl AnalysisEvent {
    pub fn new(job_id: Uuid, event: AnalysisEventName) -> Self {
        Self {
            version: ANALYSIS_EVENT_VERSION,
            job_id,
            event,
            state: None,
            progress: None,
            message: None,
            finding: None,
        }
    }

    pub fn with_state(mut self, state: JobState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn with_progress(mut self, progress: JobProgress) -> Self {
        self.progress = Some(progress);
        self
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn with_finding(mut self, finding: FindingRecord) -> Self {
        self.finding = Some(finding);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_names_use_the_documented_colon_format() {
        assert_eq!(AnalysisEventName::Queued.as_str(), "analysis:queued");
        assert_eq!(AnalysisEventName::Completed.as_str(), "analysis:completed");
        assert_eq!(
            serde_json::to_string(&AnalysisEventName::Progress).unwrap(),
            "\"analysis:progress\""
        );
    }

    #[test]
    fn event_serializes_version_and_job_id() {
        let job_id = Uuid::nil();
        let event = AnalysisEvent::new(job_id, AnalysisEventName::Started)
            .with_state(JobState::Running)
            .with_progress(JobProgress::running("load_evidence"));

        let json = serde_json::to_string(&event).unwrap();

        assert!(json.contains("\"version\":1"));
        assert!(json.contains("\"analysis:started\""));
        assert!(json.contains("\"running\""));
    }
}
