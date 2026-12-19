use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ForensicEvidence {
    pub metadata: EvidenceMetadata,
    #[serde(default)]
    pub processes: Vec<ProcessRecord>,
    #[serde(default)]
    pub scanned_processes: Vec<ProcessRecord>,
    #[serde(default)]
    pub kernel_modules: Vec<KernelModuleRecord>,
    #[serde(default)]
    pub drivers: Vec<MemoryDriverRecord>,
    #[serde(default)]
    pub network_connections: Vec<NetworkRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EvidenceMetadata {
    pub case_id: String,
    pub source_file: String,
    pub operating_system: String,
    pub acquisition_time: Option<String>,
    pub analysis_tool: String,
    pub analysis_version: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessRecord {
    pub pid: u64,
    pub ppid: Option<u64>,
    pub name: String,
    pub image_path: Option<String>,
    pub command_line: Option<String>,
    pub create_time: Option<String>,
    pub exit_time: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelModuleRecord {
    pub name: String,
    pub base_address: Option<String>,
    pub size: Option<u64>,
    pub path: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryDriverRecord {
    pub name: String,
    pub path: Option<String>,
    pub base_address: Option<String>,
    pub size: Option<u64>,
    pub sha256: Option<String>,
    pub signature_status: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRecord {
    pub protocol: String,
    pub local_address: Option<String>,
    pub local_port: Option<u16>,
    pub remote_address: Option<String>,
    pub remote_port: Option<u16>,
    pub state: Option<String>,
    pub pid: Option<u64>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverInventory {
    #[serde(default)]
    pub drivers: Vec<InventoryDriver>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryDriver {
    pub name: String,
    #[serde(alias = "image_path")]
    pub path: Option<String>,
    pub sha256: Option<String>,
    pub signature_status: Option<String>,
    #[serde(alias = "signer_subject")]
    pub signer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Informational,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub rule_id: String,
    pub title: String,
    pub severity: Severity,
    pub confidence: u8,
    pub description: String,
    pub evidence: Vec<String>,
    pub recommendation: String,
    pub related_pid: Option<u64>,
    pub related_driver: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub tool_version: String,
    pub case_id: String,
    pub generated_at: String,
    #[serde(default)]
    pub evidence_sha256: Option<String>,
    #[serde(default)]
    pub driver_inventory_sha256: Option<String>,
    pub evidence_summary: EvidenceSummary,
    pub findings: Vec<Finding>,
    pub overall_score: u32,
    pub score_interpretation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EvidenceSummary {
    pub process_count: usize,
    pub scanned_process_count: usize,
    pub kernel_module_count: usize,
    pub driver_count: usize,
    pub network_connection_count: usize,
    pub finding_count: usize,
}
