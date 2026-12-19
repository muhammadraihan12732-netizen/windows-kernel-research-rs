use module_05_memory_forensics::detection::analyze;
use module_05_memory_forensics::models::{
    EvidenceMetadata, ForensicEvidence, ProcessRecord, Severity,
};

#[test]
fn detects_process_location_indicator() {
    let evidence = ForensicEvidence {
        metadata: EvidenceMetadata {
            case_id: "TEST-002".into(),
            ..Default::default()
        },
        processes: vec![ProcessRecord {
            pid: 100,
            ppid: Some(4),
            name: "demo.exe".into(),
            image_path: Some(r"C:\Users\Student\AppData\Temp\demo.exe".into()),
            command_line: None,
            create_time: None,
            exit_time: None,
            source: "pslist".into(),
        }],
        ..Default::default()
    };

    let findings = analyze(&evidence, None);
    assert!(findings.iter().any(|item| item.rule_id == "MEM-005"));
}

#[test]
fn detects_unlinked_scanned_process() {
    let evidence = ForensicEvidence {
        metadata: EvidenceMetadata {
            case_id: "TEST-003".into(),
            ..Default::default()
        },
        scanned_processes: vec![ProcessRecord {
            pid: 900,
            ppid: Some(4),
            name: "old-process.exe".into(),
            image_path: None,
            command_line: None,
            create_time: None,
            exit_time: None,
            source: "psscan".into(),
        }],
        ..Default::default()
    };

    let findings = analyze(&evidence, None);
    assert!(findings.iter().any(|item| {
        item.rule_id == "MEM-001"
            && item.related_pid == Some(900)
            && item.severity == Severity::High
    }));
}
