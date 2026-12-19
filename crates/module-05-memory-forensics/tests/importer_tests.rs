use module_05_memory_forensics::importer::{
    load_driver_inventory, load_evidence, load_evidence_with_hash,
};
use std::fs;

#[test]
fn imports_valid_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    let json = r#"{
        "metadata": {
            "case_id": "TEST-001",
            "source_file": "test.raw",
            "operating_system": "Windows",
            "analysis_tool": "Volatility",
            "analysis_version": "3"
        },
        "processes": [],
        "scanned_processes": [],
        "kernel_modules": [],
        "drivers": [],
        "network_connections": []
    }"#;

    fs::write(&path, json).unwrap();
    let evidence = load_evidence(&path).unwrap();

    assert_eq!(evidence.metadata.case_id, "TEST-001");
    assert!(evidence.processes.is_empty());
}

#[test]
fn evidence_hash_matches_imported_file_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    let json = r#"{
        "metadata": {
            "case_id": "HASH-001",
            "source_file": "synthetic",
            "operating_system": "Windows",
            "analysis_tool": "test",
            "analysis_version": "1"
        }
    }"#;
    fs::write(&path, json).unwrap();

    let (_, hash) = load_evidence_with_hash(&path).unwrap();
    assert_eq!(
        hash,
        module_05_memory_forensics::utils::sha256_file(&path).unwrap()
    );
}

#[test]
fn rejects_evidence_without_case_id() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("evidence.json");
    let json = r#"{"metadata":{"case_id":" "}}"#;

    fs::write(&path, json).unwrap();
    assert!(load_evidence(&path).is_err());
}

#[test]
fn imports_module_04_inventory_shape() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("inventory.json");
    let json = r#"{
        "schema_version": 1,
        "drivers": [{
            "name": "example.sys",
            "image_path": "C:\\Windows\\System32\\drivers\\example.sys",
            "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "signature_status": "Valid",
            "signer_subject": "Example Publisher",
            "image_exists": true
        }]
    }"#;

    fs::write(&path, json).unwrap();
    let inventory = load_driver_inventory(&path).unwrap();

    assert_eq!(inventory.drivers.len(), 1);
    assert_eq!(
        inventory.drivers[0].path.as_deref(),
        Some(r"C:\Windows\System32\drivers\example.sys")
    );
    assert_eq!(
        inventory.drivers[0].signer.as_deref(),
        Some("Example Publisher")
    );
}
