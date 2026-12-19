//! Windows Driver Inventory and Detection Engine.

pub mod baseline;
pub mod collector;
pub mod detection;
pub mod models;
pub mod path;
pub mod report;

pub use baseline::{load_baseline, save_baseline};

pub use collector::{collect_windows, CollectorError};

pub use detection::analyze_against_baseline;

pub use models::{
    AnalysisReport, DriverInventory, DriverRecord, Finding, FindingSummary, HostInfo, Severity,
};

pub use report::{build_report, load_report, save_report};
