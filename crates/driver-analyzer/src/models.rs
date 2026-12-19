//! Driver inventory data models.
//!
//! Semua struktur menggunakan Serde agar dapat disimpan
//! dan dibaca sebagai JSON.

use serde::{Deserialize, Serialize};

/// Informasi dasar komputer yang diperiksa.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostInfo {
    pub computer_name: String,
    pub os_caption: String,
    pub os_version: String,
    pub os_build: String,
    pub architecture: String,
}

/// Satu entri driver atau driver service.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverRecord {
    /// Nama service driver.
    pub name: String,

    /// Nama yang ditampilkan Windows.
    pub display_name: String,

    /// Status service, misalnya Running atau Stopped.
    pub state: String,

    /// Boot, System, Auto, Manual, atau Disabled.
    pub start_mode: String,

    /// PathName asli yang diberikan oleh WMI.
    pub path_name: String,

    /// Path hasil normalisasi.
    pub image_path: Option<String>,

    /// true / false jika path berhasil diresolusikan.
    /// None berarti lokasi belum dapat dipastikan.
    pub image_exists: Option<bool>,

    /// Kernel Driver, File System Driver, dan sebagainya.
    pub service_type: String,

    pub started: Option<bool>,
    pub start_name: String,
    pub error_control: String,
    pub description: String,

    // Disiapkan untuk integrasi Modul 04.
    pub sha256: Option<String>,
    pub signature_status: Option<String>,
    pub signer_subject: Option<String>,
    pub signer_thumbprint: Option<String>,
}

/// Seluruh inventaris driver dari satu sesi pengumpulan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverInventory {
    pub schema_version: u32,
    pub collected_at_utc: String,
    pub host: HostInfo,
    pub drivers: Vec<DriverRecord>,
}

impl DriverInventory {
    pub fn new(collected_at_utc: String, host: HostInfo, drivers: Vec<DriverRecord>) -> Self {
        Self {
            schema_version: 1,
            collected_at_utc,
            host,
            drivers,
        }
    }

    pub fn driver_count(&self) -> usize {
        self.drivers.len()
    }
}

/// Tingkat prioritas temuan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

/// Satu temuan deteksi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub rule_id: String,
    pub severity: Severity,

    pub driver_name: Option<String>,

    pub title: String,
    pub description: String,

    pub evidence: Vec<String>,
    pub recommendation: String,
}

/// Ringkasan jumlah temuan per severity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingSummary {
    pub total: usize,
    pub info: usize,
    pub low: usize,
    pub medium: usize,
    pub high: usize,
}

impl FindingSummary {
    pub fn from_findings(findings: &[Finding]) -> Self {
        let mut summary = Self {
            total: findings.len(),
            info: 0,
            low: 0,
            medium: 0,
            high: 0,
        };

        for finding in findings {
            match finding.severity {
                Severity::Info => summary.info += 1,
                Severity::Low => summary.low += 1,
                Severity::Medium => summary.medium += 1,
                Severity::High => summary.high += 1,
            }
        }

        summary
    }
}

/// Laporan lengkap dari satu proses analisis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub schema_version: u32,
    pub generated_at_utc: String,

    pub host: HostInfo,

    pub baseline_collected_at_utc: Option<String>,

    pub inventory_count: usize,

    pub findings: Vec<Finding>,

    pub summary: FindingSummary,
}
