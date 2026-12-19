use crate::models::DetectionConfig;
use driver_analyzer::{analyze_against_baseline, DriverInventory, Finding, Severity};
use std::collections::BTreeMap;

const RULE_HASH_CHANGED: &str = "DRV-011";
const RULE_SIGNATURE_INVALID: &str = "DRV-012";
const RULE_HASH_UNAVAILABLE: &str = "DRV-013";
const RULE_SIGNATURE_CHANGED: &str = "DRV-014";
const RULE_UNSIGNED_DRIVER: &str = "DRV-015";

fn normalized_name(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

fn push_finding(
    findings: &mut Vec<Finding>,
    rule_id: &str,
    severity: Severity,
    driver_name: &str,
    title: &str,
    description: &str,
    evidence: Vec<String>,
    recommendation: &str,
) {
    findings.push(Finding {
        rule_id: rule_id.to_string(),
        severity,
        driver_name: Some(driver_name.to_string()),
        title: title.to_string(),
        description: description.to_string(),
        evidence,
        recommendation: recommendation.to_string(),
    });
}

fn rule_enabled(rule_id: &str, config: &DetectionConfig) -> bool {
    match rule_id {
        "DRV-001" => config.new_driver,
        "DRV-002" => config.missing_driver,
        "DRV-003" => config.path_change,
        "DRV-004" => config.start_mode_change,
        RULE_HASH_CHANGED | RULE_HASH_UNAVAILABLE => config.hash_change,
        RULE_SIGNATURE_INVALID | RULE_SIGNATURE_CHANGED => config.signature_change,
        RULE_UNSIGNED_DRIVER => config.unsigned_driver,
        _ => true,
    }
}

pub fn analyze_integrity(current: &DriverInventory, baseline: &DriverInventory) -> Vec<Finding> {
    analyze_integrity_with_config(current, baseline, &DetectionConfig::default())
}

pub fn analyze_integrity_with_config(
    current: &DriverInventory,
    baseline: &DriverInventory,
    config: &DetectionConfig,
) -> Vec<Finding> {
    let mut findings: Vec<Finding> = analyze_against_baseline(current, baseline)
        .into_iter()
        .filter(|finding| rule_enabled(&finding.rule_id, config))
        .collect();
    let baseline_drivers: BTreeMap<_, _> = baseline
        .drivers
        .iter()
        .map(|driver| (normalized_name(&driver.name), driver))
        .collect();

    for driver in &current.drivers {
        if let Some(previous) = baseline_drivers.get(&normalized_name(&driver.name)) {
            if let (Some(old_hash), Some(new_hash)) =
                (previous.sha256.as_deref(), driver.sha256.as_deref())
            {
                if !old_hash.eq_ignore_ascii_case(new_hash) {
                    push_finding(
                        &mut findings,
                        RULE_HASH_CHANGED,
                        Severity::High,
                        &driver.name,
                        "Driver image hash changed",
                        "SHA-256 image driver berbeda dari baseline.",
                        vec![
                            format!("Baseline SHA-256: {old_hash}"),
                            format!("Current SHA-256: {new_hash}"),
                        ],
                        "Verifikasi pembaruan driver, sumber paket, dan tanda tangan digital sebelum mengambil tindakan.",
                    );
                }
            } else if previous.sha256.is_some()
                && driver.sha256.is_none()
                && driver.image_exists != Some(false)
            {
                push_finding(
                    &mut findings,
                    RULE_HASH_UNAVAILABLE,
                    Severity::Medium,
                    &driver.name,
                    "Driver image hash unavailable",
                    "Baseline memiliki hash, tetapi hash inventaris saat ini tidak tersedia.",
                    vec![
                        format!("Baseline SHA-256: {:?}", previous.sha256),
                        format!("Current image path: {:?}", driver.image_path),
                        format!("Image exists: {:?}", driver.image_exists),
                    ],
                    "Pastikan path dapat diakses dan ulangi pengumpulan integritas.",
                );
            }

            if let (Some(old_status), Some(new_status)) = (
                previous.signature_status.as_deref(),
                driver.signature_status.as_deref(),
            ) {
                if !old_status.eq_ignore_ascii_case(new_status) {
                    push_finding(
                        &mut findings,
                        RULE_SIGNATURE_CHANGED,
                        Severity::Medium,
                        &driver.name,
                        "Driver signature status changed",
                        "Status Authenticode berbeda dari baseline.",
                        vec![
                            format!("Baseline status: {old_status}"),
                            format!("Current status: {new_status}"),
                        ],
                        "Periksa perubahan sertifikat, status kepercayaan, dan sumber distribusi driver.",
                    );
                }
            }
        }

        if let Some(status) = driver.signature_status.as_deref() {
            if status.eq_ignore_ascii_case("NotSigned") {
                push_finding(
                    &mut findings,
                    RULE_UNSIGNED_DRIVER,
                    Severity::Medium,
                    &driver.name,
                    "Driver image is not signed",
                    "Authenticode melaporkan bahwa file driver tidak memiliki tanda tangan.",
                    vec![format!("Image path: {:?}", driver.image_path)],
                    "Pastikan driver memang diharapkan tidak bertanda tangan dan verifikasi sumber file.",
                );
            } else if !status.eq_ignore_ascii_case("Valid") {
                let high = status.eq_ignore_ascii_case("HashMismatch");
                push_finding(
                    &mut findings,
                    RULE_SIGNATURE_INVALID,
                    if high { Severity::High } else { Severity::Medium },
                    &driver.name,
                    "Driver signature requires review",
                    "Status Authenticode tidak menunjukkan tanda tangan yang valid.",
                    vec![
                        format!("Signature status: {status}"),
                        format!("Signer: {:?}", driver.signer_subject),
                        format!("Thumbprint: {:?}", driver.signer_thumbprint),
                    ],
                    "Periksa status sertifikat, rantai kepercayaan, dan sumber driver. Temuan ini sendiri bukan bukti malware.",
                );
            }
        }
    }

    findings.retain(|finding| rule_enabled(&finding.rule_id, config));
    findings
}
