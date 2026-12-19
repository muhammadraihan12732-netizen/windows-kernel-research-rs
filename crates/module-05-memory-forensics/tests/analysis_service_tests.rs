use module_05_memory_forensics::analysis::{
    AnalysisProgress, AnalysisRequest, AnalysisService, AnalysisStage, StageStatus,
};
use std::fs;

fn evidence_file(dir: &tempfile::TempDir) -> std::path::PathBuf {
    let path = dir.path().join("evidence.json");
    fs::write(
        &path,
        r#"{
            "metadata": {
                "case_id": "SERVICE-001",
                "source_file": "synthetic",
                "operating_system": "Windows",
                "analysis_tool": "test",
                "analysis_version": "1"
            },
            "processes": [],
            "scanned_processes": [{
                "pid": 900,
                "ppid": 4,
                "name": "orphan.exe",
                "source": "synthetic"
            }]
        }"#,
    )
    .unwrap();
    path
}

#[test]
fn service_returns_metrics_saves_report_and_emits_progress() {
    let dir = tempfile::tempdir().unwrap();
    let evidence_path = evidence_file(&dir);
    let output_path = dir.path().join("reports").join("report.json");
    let request = AnalysisRequest {
        evidence_path,
        inventory_path: None,
        output_path: Some(output_path.clone()),
    };
    let mut progress = Vec::<AnalysisProgress>::new();

    let result = AnalysisService
        .analyze(&request, |event| progress.push(event))
        .unwrap();

    assert_eq!(result.report.evidence_summary.finding_count, 1);
    assert_eq!(result.metrics.finding_count, 1);
    assert_eq!(result.metrics.high_count, 1);
    assert_eq!(result.metrics.findings_by_rule.get("MEM-001"), Some(&1));
    assert_eq!(result.metrics.average_confidence, Some(65.0));
    assert_eq!(
        result.report.evidence_sha256.as_deref().map(str::len),
        Some(64)
    );
    assert!(result.report.driver_inventory_sha256.is_none());
    assert!(output_path.is_file());
    assert_eq!(
        progress
            .iter()
            .find(|event| event.stage == AnalysisStage::LoadInventory)
            .unwrap()
            .status,
        StageStatus::Skipped
    );
    assert_eq!(progress.last().unwrap().stage, AnalysisStage::Complete);
}

#[test]
fn service_rejects_output_that_would_overwrite_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let evidence_path = evidence_file(&dir);
    let original = fs::read(&evidence_path).unwrap();
    let request = AnalysisRequest {
        evidence_path: evidence_path.clone(),
        inventory_path: None,
        output_path: Some(evidence_path.clone()),
    };

    let error = AnalysisService
        .analyze(&request, |_| {})
        .expect_err("output must not overwrite the source evidence");

    assert!(error.to_string().contains("tidak boleh menimpa"));
    assert_eq!(fs::read(evidence_path).unwrap(), original);
}

#[test]
fn service_handles_empty_findings_without_a_report_file() {
    let dir = tempfile::tempdir().unwrap();
    let evidence_path = dir.path().join("clean-evidence.json");
    fs::write(
        &evidence_path,
        r#"{
            "metadata": {
                "case_id": "SERVICE-EMPTY",
                "source_file": "synthetic",
                "operating_system": "Windows",
                "analysis_tool": "test",
                "analysis_version": "1"
            },
            "processes": [{
                "pid": 4,
                "name": "system",
                "source": "synthetic"
            }]
        }"#,
    )
    .unwrap();
    let request = AnalysisRequest {
        evidence_path,
        inventory_path: None,
        output_path: None,
    };

    let result = AnalysisService.analyze(&request, |_| {}).unwrap();

    assert_eq!(result.metrics.finding_count, 0);
    assert_eq!(result.metrics.average_confidence, None);
    assert_eq!(result.report.evidence_summary.finding_count, 0);
}

#[test]
fn service_reports_the_pipeline_stage_that_failed() {
    let dir = tempfile::tempdir().unwrap();
    let request = AnalysisRequest {
        evidence_path: dir.path().join("missing.json"),
        inventory_path: None,
        output_path: None,
    };
    let mut progress = Vec::<AnalysisProgress>::new();

    let error = AnalysisService
        .analyze(&request, |event| progress.push(event))
        .expect_err("missing evidence must fail analysis");

    assert!(error.to_string().contains("Gagal mengimpor evidence"));
    let failed = progress.last().unwrap();
    assert_eq!(failed.stage, AnalysisStage::LoadEvidence);
    assert_eq!(failed.status, StageStatus::Failed);
    assert!(failed.message.is_some());
}
