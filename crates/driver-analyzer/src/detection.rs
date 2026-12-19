//! Driver change and anomaly detection engine.
//!
//! Detection is rule-based and deterministic.
//! Findings are investigation indicators, not malware verdicts.

use crate::models::{DriverInventory, DriverRecord, Finding, Severity};

use crate::path::paths_equal;

use std::collections::BTreeMap;

/// Rule ID untuk driver baru.
const RULE_NEW_DRIVER: &str = "DRV-001";

/// Rule ID untuk driver baseline yang tidak ditemukan.
const RULE_REMOVED_DRIVER: &str = "DRV-002";

/// Rule ID untuk perubahan image path.
const RULE_IMAGE_PATH_CHANGED: &str = "DRV-003";

/// Rule ID untuk perubahan start mode.
const RULE_START_MODE_CHANGED: &str = "DRV-004";

/// Rule ID untuk perubahan service type.
const RULE_SERVICE_TYPE_CHANGED: &str = "DRV-005";

/// Rule ID untuk file driver yang tidak ditemukan.
const RULE_IMAGE_MISSING: &str = "DRV-006";

/// Rule ID untuk path di lokasi yang dapat ditulis pengguna.
const RULE_USER_WRITABLE_PATH: &str = "DRV-007";

/// Rule ID untuk perubahan runtime state.
const RULE_STATE_CHANGED: &str = "DRV-008";

/// Rule ID untuk duplikasi nama driver.
const RULE_DUPLICATE_NAME: &str = "DRV-009";

/// Rule ID untuk path yang tidak dapat diresolusikan.
const RULE_PATH_UNRESOLVED: &str = "DRV-010";

fn normalized_name(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

fn normalized_value(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

fn push_finding(
    findings: &mut Vec<Finding>,
    rule_id: &str,
    severity: Severity,
    driver_name: Option<&str>,
    title: &str,
    description: &str,
    evidence: Vec<String>,
    recommendation: &str,
) {
    findings.push(Finding {
        rule_id: rule_id.to_string(),
        severity,
        driver_name: driver_name.map(str::to_string),
        title: title.to_string(),
        description: description.to_string(),
        evidence,
        recommendation: recommendation.to_string(),
    });
}

/// Membentuk peta nama driver ke record.
///
/// BTreeMap membuat urutan hasil konsisten sehingga laporan
/// dan unit test lebih mudah direproduksi.
fn index_drivers<'a>(records: &'a [DriverRecord]) -> BTreeMap<String, &'a DriverRecord> {
    let mut map = BTreeMap::new();

    for driver in records {
        map.insert(normalized_name(&driver.name), driver);
    }

    map
}

fn is_user_writable_location(path: &str) -> bool {
    let normalized = path.to_ascii_lowercase();

    let indicators = [
        "\\users\\public\\",
        "\\appdata\\local\\temp\\",
        "\\appdata\\roaming\\",
        "\\windows\\temp\\",
        "\\downloads\\",
        "\\desktop\\",
    ];

    indicators
        .iter()
        .any(|indicator| normalized.contains(indicator))
}

/// Menilai perubahan inventaris dibanding baseline.
///
/// Fungsi ini tidak mengklasifikasikan driver sebagai malware.
/// Hasilnya adalah daftar perubahan dan indikator untuk ditinjau.
pub fn analyze_against_baseline(
    current: &DriverInventory,
    baseline: &DriverInventory,
) -> Vec<Finding> {
    let mut findings = Vec::new();

    let current_map = index_drivers(&current.drivers);
    let baseline_map = index_drivers(&baseline.drivers);

    // -------------------------------------------------
    // 1. Duplicate name check
    // -------------------------------------------------

    let mut name_counts = BTreeMap::<String, usize>::new();

    for driver in &current.drivers {
        *name_counts
            .entry(normalized_name(&driver.name))
            .or_insert(0) += 1;
    }

    for (name, count) in &name_counts {
        if *count > 1 {
            push_finding(
                &mut findings,
                RULE_DUPLICATE_NAME,
                Severity::Medium,
                Some(name),
                "Duplicate driver service name",
                "Inventaris memuat lebih dari satu entri dengan nama service yang sama.",
                vec![
                    format!("Normalized name: {name}"),
                    format!("Occurrences: {count}"),
                ],
                "Tinjau sumber data WMI dan cocokkan entri dengan konfigurasi service Windows.",
            );
        }
    }

    // -------------------------------------------------
    // 2. New driver check
    // -------------------------------------------------

    for (key, driver) in &current_map {
        if !baseline_map.contains_key(key) {
            push_finding(
                &mut findings,
                RULE_NEW_DRIVER,
                Severity::Low,
                Some(&driver.name),
                "New driver service detected",
                "Driver service ini tidak ditemukan pada baseline.",
                vec![
                    format!("Name: {}", driver.name),
                    format!("Display name: {}", driver.display_name),
                    format!("Start mode: {}", driver.start_mode),
                    format!("State: {}", driver.state),
                    format!("Image path: {:?}", driver.image_path),
                ],
                "Verifikasi waktu instalasi, sumber paket driver, vendor, dan tanda tangan digital pada Modul 04.",
            );
        }
    }

    // -------------------------------------------------
    // 3. Removed driver check
    // -------------------------------------------------

    for (key, driver) in &baseline_map {
        if !current_map.contains_key(key) {
            push_finding(
                &mut findings,
                RULE_REMOVED_DRIVER,
                Severity::Info,
                Some(&driver.name),
                "Baseline driver not found",
                "Driver yang tercatat di baseline tidak ditemukan dalam inventaris terbaru.",
                vec![
                    format!("Name: {}", driver.name),
                    format!("Baseline path: {:?}", driver.image_path),
                ],
                "Periksa apakah driver memang dihapus melalui pembaruan, uninstall, atau perubahan konfigurasi yang sah.",
            );
        }
    }

    // -------------------------------------------------
    // 4. Changed property checks
    // -------------------------------------------------

    for (key, current_driver) in &current_map {
        let Some(baseline_driver) = baseline_map.get(key) else {
            continue;
        };

        // Image path.
        let path_changed =
            if current_driver.image_path.is_some() || baseline_driver.image_path.is_some() {
                !paths_equal(
                    current_driver.image_path.as_deref(),
                    baseline_driver.image_path.as_deref(),
                )
            } else {
                !normalized_value(&current_driver.path_name)
                    .eq(&normalized_value(&baseline_driver.path_name))
            };

        if path_changed {
            push_finding(
                &mut findings,
                RULE_IMAGE_PATH_CHANGED,
                Severity::Medium,
                Some(&current_driver.name),
                "Driver image path changed",
                "Lokasi image driver berbeda dari data baseline.",
                vec![
                    format!(
                        "Baseline image path: {:?}",
                        baseline_driver.image_path
                    ),
                    format!(
                        "Current image path: {:?}",
                        current_driver.image_path
                    ),
                    format!(
                        "Current raw PathName: {}",
                        current_driver.path_name
                    ),
                ],
                "Verifikasi apakah perubahan berasal dari pembaruan driver resmi atau perubahan konfigurasi yang tidak diharapkan.",
            );
        }

        // Start mode.
        if !normalized_value(&current_driver.start_mode)
            .eq(&normalized_value(&baseline_driver.start_mode))
        {
            push_finding(
                &mut findings,
                RULE_START_MODE_CHANGED,
                Severity::Medium,
                Some(&current_driver.name),
                "Driver start mode changed",
                "Konfigurasi StartMode berbeda dari baseline.",
                vec![
                    format!("Baseline: {}", baseline_driver.start_mode),
                    format!("Current: {}", current_driver.start_mode),
                ],
                "Periksa riwayat pembaruan, kebijakan startup, dan perubahan konfigurasi service.",
            );
        }

        // Service type.
        if !normalized_value(&current_driver.service_type)
            .eq(&normalized_value(&baseline_driver.service_type))
        {
            push_finding(
                &mut findings,
                RULE_SERVICE_TYPE_CHANGED,
                Severity::Medium,
                Some(&current_driver.name),
                "Driver service type changed",
                "ServiceType berbeda dari baseline.",
                vec![
                    format!("Baseline: {}", baseline_driver.service_type),
                    format!("Current: {}", current_driver.service_type),
                ],
                "Cocokkan perubahan dengan dokumentasi vendor dan inventaris perangkat.",
            );
        }

        // Runtime state.
        if !normalized_value(&current_driver.state).eq(&normalized_value(&baseline_driver.state)) {
            push_finding(
                &mut findings,
                RULE_STATE_CHANGED,
                Severity::Info,
                Some(&current_driver.name),
                "Driver runtime state changed",
                "Status driver berbeda dari snapshot baseline.",
                vec![
                    format!(
                        "Baseline: {}",
                        baseline_driver.state
                    ),
                    format!(
                        "Current: {}",
                        current_driver.state
                    ),
                ],
                "Tentukan apakah perubahan terjadi karena startup, shutdown, pembaruan, atau operasi normal sistem.",
            );
        }
    }

    // -------------------------------------------------
    // 5. Current image file checks
    // -------------------------------------------------

    for driver in &current.drivers {
        if driver.image_exists == Some(false) {
            push_finding(
                &mut findings,
                RULE_IMAGE_MISSING,
                Severity::Medium,
                Some(&driver.name),
                "Driver image file not found",
                "Collector berhasil memeriksa path absolut, tetapi file tidak ditemukan.",
                vec![
                    format!("PathName: {}", driver.path_name),
                    format!("Resolved path: {:?}", driver.image_path),
                    format!("State: {}", driver.state),
                    format!("Started: {:?}", driver.started),
                ],
                "Verifikasi path, penghapusan file, dan status konfigurasi service. Jangan langsung menyimpulkan adanya rootkit.",
            );
        }

        if let Some(path) = driver.image_path.as_deref() {
            if is_user_writable_location(path) {
                push_finding(
                    &mut findings,
                    RULE_USER_WRITABLE_PATH,
                    Severity::Medium,
                    Some(&driver.name),
                    "Driver image located in a user-writable area",
                    "Path driver berada di lokasi yang umumnya dapat ditulis oleh pengguna biasa.",
                    vec![
                        format!("Resolved path: {path}"),
                    ],
                    "Verifikasi pemilik file, ACL, sumber instalasi, tanda tangan digital, dan kebutuhan bisnis driver tersebut.",
                );
            }
        }

        if !driver.path_name.trim().is_empty() && driver.image_path.is_none() {
            push_finding(
                &mut findings,
                RULE_PATH_UNRESOLVED,
                Severity::Info,
                Some(&driver.name),
                "Driver image path could not be resolved",
                "PathName tersedia, tetapi normalisasi belum menghasilkan lokasi yang dapat diperiksa.",
                vec![
                    format!("Raw PathName: {}", driver.path_name),
                ],
                "Tinjau format path dan variabel lingkungan. Jangan menganggap file hilang sebelum resolusi path berhasil.",
            );
        }
    }

    // -------------------------------------------------
    // 6. Empty result
    // -------------------------------------------------

    if findings.is_empty() {
        push_finding(
            &mut findings,
            "DRV-000",
            Severity::Info,
            None,
            "No configured detection rule triggered",
            "Tidak ada perubahan atau indikator yang ditandai oleh rule Modul 03.",
            Vec::new(),
            "Lanjutkan pemeriksaan integritas hash, tanda tangan digital, serta bukti forensik lain. Hasil ini tidak membuktikan sistem bebas malware.",
        );
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::models::{DriverInventory, DriverRecord, HostInfo};

    fn host() -> HostInfo {
        HostInfo {
            computer_name: "LAB-PC".to_string(),
            os_caption: "Windows Test".to_string(),
            os_version: "10.0".to_string(),
            os_build: "00000".to_string(),
            architecture: "64-bit".to_string(),
        }
    }

    fn make_driver(name: &str, path: &str, start_mode: &str, state: &str) -> DriverRecord {
        DriverRecord {
            name: name.to_string(),
            display_name: name.to_string(),
            state: state.to_string(),
            start_mode: start_mode.to_string(),
            path_name: path.to_string(),
            image_path: Some(path.to_string()),
            image_exists: Some(true),
            service_type: "Kernel Driver".to_string(),
            started: Some(state == "Running"),
            start_name: String::new(),
            error_control: "Normal".to_string(),
            description: String::new(),
            sha256: None,
            signature_status: None,
            signer_subject: None,
            signer_thumbprint: None,
        }
    }

    fn inventory(drivers: Vec<DriverRecord>) -> DriverInventory {
        DriverInventory::new("2026-12-14T00:00:00Z".to_string(), host(), drivers)
    }

    #[test]
    fn detects_new_driver() {
        let baseline = inventory(vec![]);

        let current = inventory(vec![make_driver(
            "NewDriver",
            r"C:\Windows\System32\drivers\new.sys",
            "Manual",
            "Stopped",
        )]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == RULE_NEW_DRIVER }));
    }

    #[test]
    fn detects_changed_start_mode() {
        let baseline = inventory(vec![make_driver(
            "ExampleDriver",
            r"C:\Windows\System32\drivers\example.sys",
            "Manual",
            "Stopped",
        )]);

        let current = inventory(vec![make_driver(
            "ExampleDriver",
            r"C:\Windows\System32\drivers\example.sys",
            "Auto",
            "Stopped",
        )]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == RULE_START_MODE_CHANGED }));
    }

    #[test]
    fn detects_changed_image_path() {
        let baseline = inventory(vec![make_driver(
            "ExampleDriver",
            r"C:\Windows\System32\drivers\example.sys",
            "Manual",
            "Stopped",
        )]);

        let current = inventory(vec![make_driver(
            "ExampleDriver",
            r"C:\Temp\example.sys",
            "Manual",
            "Stopped",
        )]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == RULE_IMAGE_PATH_CHANGED }));
    }

    #[test]
    fn detects_removed_driver() {
        let baseline = inventory(vec![make_driver(
            "OldDriver",
            r"C:\Windows\System32\drivers\old.sys",
            "Manual",
            "Stopped",
        )]);

        let current = inventory(vec![]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == RULE_REMOVED_DRIVER }));
    }

    #[test]
    fn detects_missing_image_file() {
        let mut driver = make_driver(
            "MissingDriver",
            r"C:\Windows\System32\drivers\missing.sys",
            "System",
            "Stopped",
        );

        driver.image_exists = Some(false);

        let current = inventory(vec![driver]);
        let baseline = inventory(vec![]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == RULE_IMAGE_MISSING }));
    }

    #[test]
    fn detects_user_writable_location() {
        let current = inventory(vec![make_driver(
            "DemoDriver",
            r"C:\Users\Public\Demo\demo.sys",
            "Manual",
            "Stopped",
        )]);

        let baseline = inventory(vec![]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == RULE_USER_WRITABLE_PATH }));
    }

    #[test]
    fn detects_duplicate_names() {
        let current = inventory(vec![
            make_driver(
                "ExampleDriver",
                r"C:\Windows\System32\drivers\a.sys",
                "Manual",
                "Stopped",
            ),
            make_driver(
                "ExampleDriver",
                r"C:\Windows\System32\drivers\b.sys",
                "Manual",
                "Stopped",
            ),
        ]);

        let baseline = inventory(vec![]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == RULE_DUPLICATE_NAME }));
    }

    #[test]
    fn no_change_produces_info_finding() {
        let driver = make_driver(
            "StableDriver",
            r"C:\Windows\System32\drivers\stable.sys",
            "Manual",
            "Stopped",
        );

        let baseline = inventory(vec![driver.clone()]);
        let current = inventory(vec![driver]);

        let findings = analyze_against_baseline(&current, &baseline);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, "DRV-000");
    }
}
