//! Cross-layer driver inventory views.
//!
//! These structures mirror `driver_analyzer::DriverInventory` but live in the
//! contracts crate so the desktop layer and TypeScript client share one stable
//! serialization shape, independent of internal analysis models.

use serde::{Deserialize, Serialize};

/// Host identity captured during collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostView {
    pub computer_name: String,
    pub os_caption: String,
    pub os_version: String,
    pub os_build: String,
    pub architecture: String,
}

/// One driver record as shown in the desktop UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriverView {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub start_mode: String,
    pub path_name: String,
    pub image_path: Option<String>,
    pub image_exists: Option<bool>,
    pub service_type: String,
    pub started: Option<bool>,
    pub start_name: String,
    pub error_control: String,
    pub description: String,
    pub sha256: Option<String>,
    pub signature_status: Option<String>,
    pub signer_subject: Option<String>,
    pub signer_thumbprint: Option<String>,
}

/// Full inventory view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriverInventoryView {
    pub schema_version: u32,
    pub collected_at_utc: String,
    pub host: HostView,
    pub drivers: Vec<DriverView>,
}

impl DriverInventoryView {
    pub fn driver_count(&self) -> usize {
        self.drivers.len()
    }
}

/// Baseline comparison counts used by the integrity page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineDiffSummary {
    pub current_count: usize,
    pub baseline_count: usize,
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
}
