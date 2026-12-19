//! Shared contracts for the KernelLab desktop platform.
//!
//! This crate owns the serializable types that cross the Rust/TypeScript and
//! service/module boundaries: unified severities, findings, jobs, evidence
//! metadata, reports, settings, audit events, and analysis events.
//!
//! It deliberately has no dependency on the analysis crates so adapters can map
//! legacy module output into these types without creating dependency cycles.

pub mod error;
pub mod events;
pub mod ids;
pub mod models;

pub use error::{AppError, ErrorResponse};
pub use events::{AnalysisEvent, AnalysisEventName};
pub use ids::{FindingId, JobId};
pub use models::*;
