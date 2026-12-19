use driver_analyzer::{DriverInventory, DriverRecord, HostInfo, Severity};
use module_04_driver_integrity::{
    analyze_integrity, analyze_integrity_with_config, DetectionConfig,
};

fn driver(hash: Option<&str>, signature: Option<&str>) -> DriverRecord {
    DriverRecord {
        name: "ExampleDriver".into(),
        display_name: "Example Driver".into(),
        state: "Running".into(),
        start_mode: "Auto".into(),
        path_name: r"C:\Windows\System32\drivers\example.sys".into(),
        image_path: Some(r"C:\Windows\System32\drivers\example.sys".into()),
        image_exists: Some(true),
        service_type: "Kernel Driver".into(),
        started: Some(true),
        start_name: String::new(),
        error_control: "Normal".into(),
        description: String::new(),
        sha256: hash.map(str::to_string),
        signature_status: signature.map(str::to_string),
        signer_subject: None,
        signer_thumbprint: None,
    }
}

fn inventory(driver: DriverRecord) -> DriverInventory {
    DriverInventory::new(
        "2026-12-14T00:00:00Z".into(),
        HostInfo {
            computer_name: "TEST".into(),
            os_caption: "Test OS".into(),
            os_version: "1".into(),
            os_build: "1".into(),
            architecture: "64-bit".into(),
        },
        vec![driver],
    )
}

#[test]
fn changed_hash_is_high_severity() {
    let baseline = inventory(driver(Some("old-hash"), Some("Valid")));
    let current = inventory(driver(Some("new-hash"), Some("Valid")));

    let findings = analyze_integrity(&current, &baseline);

    assert!(findings
        .iter()
        .any(|finding| { finding.rule_id == "DRV-011" && finding.severity == Severity::High }));
}

#[test]
fn invalid_signature_is_reported() {
    let baseline = inventory(driver(Some("same-hash"), Some("Valid")));
    let current = inventory(driver(Some("same-hash"), Some("NotSigned")));

    let findings = analyze_integrity(&current, &baseline);

    assert!(findings
        .iter()
        .any(|finding| { finding.rule_id == "DRV-015" && finding.severity == Severity::Medium }));
}

#[test]
fn signature_status_change_is_reported() {
    let baseline = inventory(driver(Some("same-hash"), Some("Valid")));
    let current = inventory(driver(Some("same-hash"), Some("NotTrusted")));

    let findings = analyze_integrity(&current, &baseline);

    assert!(findings
        .iter()
        .any(|finding| { finding.rule_id == "DRV-014" && finding.severity == Severity::Medium }));
}

#[test]
fn disabled_hash_rule_suppresses_hash_findings() {
    let baseline = inventory(driver(Some("old-hash"), Some("Valid")));
    let current = inventory(driver(Some("new-hash"), Some("Valid")));
    let config = DetectionConfig {
        hash_change: false,
        ..DetectionConfig::default()
    };

    let findings = analyze_integrity_with_config(&current, &baseline, &config);

    assert!(!findings
        .iter()
        .any(|finding| { finding.rule_id == "DRV-011" || finding.rule_id == "DRV-013" }));
}
