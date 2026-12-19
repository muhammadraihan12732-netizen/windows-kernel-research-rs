use module_05_memory_forensics::correlation::{find_hash_mismatches, find_unlinked_processes};
use module_05_memory_forensics::models::{
    DriverInventory, EvidenceMetadata, ForensicEvidence, InventoryDriver, MemoryDriverRecord,
    ProcessRecord,
};

fn process(pid: u64, source: &str) -> ProcessRecord {
    ProcessRecord {
        pid,
        ppid: Some(4),
        name: format!("process-{pid}.exe"),
        image_path: None,
        command_line: None,
        create_time: None,
        exit_time: None,
        source: source.into(),
    }
}

#[test]
fn detects_scanned_pid_not_in_process_list() {
    let evidence = ForensicEvidence {
        metadata: EvidenceMetadata {
            case_id: "TEST-004".into(),
            ..Default::default()
        },
        processes: vec![process(4, "pslist")],
        scanned_processes: vec![process(4, "psscan"), process(900, "psscan")],
        ..Default::default()
    };

    assert_eq!(find_unlinked_processes(&evidence), vec![900]);
}

#[test]
fn hash_comparison_requires_matching_path_and_valid_sha256() {
    let evidence = ForensicEvidence {
        metadata: EvidenceMetadata {
            case_id: "TEST-005".into(),
            ..Default::default()
        },
        drivers: vec![MemoryDriverRecord {
            name: "example.sys".into(),
            path: Some(r"C:\Windows\drivers\example.sys".into()),
            base_address: None,
            size: None,
            sha256: Some("a".repeat(64)),
            signature_status: None,
            source: "synthetic".into(),
        }],
        ..Default::default()
    };
    let inventory = DriverInventory {
        drivers: vec![InventoryDriver {
            name: "EXAMPLE.SYS".into(),
            path: Some(r"c:\windows\drivers\example.sys".into()),
            sha256: Some("b".repeat(64)),
            signature_status: None,
            signer: None,
        }],
    };

    assert_eq!(
        find_hash_mismatches(&evidence, &inventory),
        vec!["example.sys"]
    );

    let wrong_path = DriverInventory {
        drivers: vec![InventoryDriver {
            name: "example.sys".into(),
            path: Some(r"C:\other\example.sys".into()),
            sha256: Some("b".repeat(64)),
            signature_status: None,
            signer: None,
        }],
    };
    assert!(find_hash_mismatches(&evidence, &wrong_path).is_empty());
}
