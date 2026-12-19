//! Shared data models.

pub mod audit;
pub mod dashboard;
pub mod driver;
pub mod evidence;
pub mod finding;
pub mod job;
pub mod memory;
pub mod report;
pub mod settings;
pub mod severity;

pub use audit::AuditEvent;
pub use dashboard::{DashboardSnapshot, SystemHealth};
pub use driver::{BaselineDiffSummary, DriverInventoryView, DriverView, HostView};
pub use evidence::{EvidenceMetadata, EvidenceSummary, EvidenceValidation};
pub use finding::{FindingRecord, FindingSource, FindingStatus, SeverityCounts};
pub use job::{JobError, JobKind, JobProgress, JobRecord, JobState};
pub use memory::MemoryAnalysisView;
pub use report::{score_interpretation, ReportFormat, ReportProvenance, ReportRecord};
pub use settings::{AppSettings, Theme};
pub use severity::Severity;
