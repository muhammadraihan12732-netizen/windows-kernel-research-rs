pub mod baseline;
pub mod collector;
pub mod detection;
pub mod integrity;
pub mod models;
pub mod report;
pub mod signature;

pub use baseline::{load_integrity_baseline, save_integrity_baseline};
pub use collector::collect_windows;
pub use detection::{analyze_integrity, analyze_integrity_with_config};
pub use integrity::{enrich_inventory, IntegrityError};
pub use models::{AnalyzerConfig, DetectionConfig, IntegrityReport};
pub use report::{build_report, save_report};
