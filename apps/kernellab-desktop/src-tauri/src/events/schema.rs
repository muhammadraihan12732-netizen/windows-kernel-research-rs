//! Event schema constants shared with the TypeScript client.

/// Event names emitted by the backend. Keep in sync with
/// `apps/kernellab-desktop/src/types/events.ts`.
pub const ANALYSIS_QUEUED: &str = "analysis:queued";
pub const ANALYSIS_STARTED: &str = "analysis:started";
pub const ANALYSIS_PROGRESS: &str = "analysis:progress";
pub const ANALYSIS_FINDING: &str = "analysis:finding";
pub const ANALYSIS_COMPLETED: &str = "analysis:completed";
pub const ANALYSIS_FAILED: &str = "analysis:failed";
pub const ANALYSIS_CANCELLED: &str = "analysis:cancelled";

/// Payload schema version. Bump when a breaking field change is introduced.
pub const ANALYSIS_EVENT_VERSION: u8 = 1;

pub const ALL_ANALYSIS_EVENTS: [&str; 7] = [
    ANALYSIS_QUEUED,
    ANALYSIS_STARTED,
    ANALYSIS_PROGRESS,
    ANALYSIS_FINDING,
    ANALYSIS_COMPLETED,
    ANALYSIS_FAILED,
    ANALYSIS_CANCELLED,
];
