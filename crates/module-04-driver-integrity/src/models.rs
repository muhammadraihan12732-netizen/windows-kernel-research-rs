use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AnalyzerConfig {
    pub schema_version: u32,
    pub application: String,
    pub hash_algorithm: String,
    pub signature_provider: String,
    pub baseline_path: String,
    pub inventory_path: String,
    pub report_path: String,
    pub verify_signatures: bool,
    pub detection: DetectionConfig,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            application: "Windows Driver Integrity Analyzer".to_string(),
            hash_algorithm: "SHA-256".to_string(),
            signature_provider: "Windows Authenticode".to_string(),
            baseline_path: "data/baseline.json".to_string(),
            inventory_path: "data/latest-inventory.json".to_string(),
            report_path: "reports/latest-report.json".to_string(),
            verify_signatures: true,
            detection: DetectionConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DetectionConfig {
    pub new_driver: bool,
    pub missing_driver: bool,
    pub hash_change: bool,
    pub path_change: bool,
    pub start_mode_change: bool,
    pub signature_change: bool,
    pub unsigned_driver: bool,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            new_driver: true,
            missing_driver: true,
            hash_change: true,
            path_change: true,
            start_mode_change: true,
            signature_change: true,
            unsigned_driver: true,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SignatureEnvelope {
    pub signatures: Vec<SignatureRecord>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignatureRecord {
    pub path: String,
    pub status: String,
    pub subject: Option<String>,
    pub thumbprint: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IntegrityReport {
    pub schema_version: u32,
    pub generated_at_utc: String,
    pub inventory: driver_analyzer::DriverInventory,
    pub findings: Vec<driver_analyzer::Finding>,
    pub summary: driver_analyzer::FindingSummary,
}
