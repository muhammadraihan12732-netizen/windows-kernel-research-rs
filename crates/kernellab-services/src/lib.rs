//! Backend services that orchestrate the existing analysis crates.
//!
//! The services do not reimplement decoding, detection, or scoring. They adapt
//! the legacy module outputs into the unified contracts in
//! `kernellab-contracts`, run blocking analysis on Tokio's blocking pool, and
//! expose a registry that the Tauri command layer calls into.

pub mod adapters;
pub mod audit;
pub mod dashboard;
pub mod driver_inventory;
pub mod evidence;
pub mod findings;
pub mod integrity;
pub mod ioctl;
pub mod memory_forensics;
pub mod registry;
pub mod reports;
pub mod settings;

pub use adapters::ioctl_core::IoctlDecode;
pub use registry::ServiceRegistry;

/// Converts a Tokio join error into a typed application error.
pub(crate) fn join_error(error: tokio::task::JoinError) -> kernellab_contracts::AppError {
    kernellab_contracts::AppError::Internal(format!("blocking analysis task failed: {error}"))
}
