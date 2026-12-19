use crate::detection;
use crate::importer;
use crate::models::{AnalysisReport, Finding, Severity};
use crate::normalizer;
use crate::report;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AnalysisRequest {
    pub evidence_path: PathBuf,
    pub inventory_path: Option<PathBuf>,
    pub output_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisStage {
    LoadEvidence,
    LoadInventory,
    Normalize,
    Detect,
    BuildReport,
    SaveReport,
    Complete,
}

impl AnalysisStage {
    pub fn label(self) -> &'static str {
        match self {
            Self::LoadEvidence => "Importing forensic evidence...",
            Self::LoadInventory => "Loading optional driver inventory...",
            Self::Normalize => "Normalizing evidence...",
            Self::Detect => "Running detection rules...",
            Self::BuildReport => "Building forensic report...",
            Self::SaveReport => "Saving report...",
            Self::Complete => "Analysis complete.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    Started,
    Completed,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisProgress {
    pub stage: AnalysisStage,
    pub status: StageStatus,
    pub step: usize,
    pub total_steps: usize,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetrics {
    pub finding_count: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub informational_count: usize,
    pub average_confidence: Option<f64>,
    pub findings_by_rule: BTreeMap<String, usize>,
}

impl AnalysisMetrics {
    fn from_findings(findings: &[Finding]) -> Self {
        let mut metrics = Self {
            finding_count: findings.len(),
            critical_count: 0,
            high_count: 0,
            medium_count: 0,
            low_count: 0,
            informational_count: 0,
            average_confidence: None,
            findings_by_rule: BTreeMap::new(),
        };
        let mut confidence_total = 0u64;

        for finding in findings {
            match &finding.severity {
                Severity::Critical => metrics.critical_count += 1,
                Severity::High => metrics.high_count += 1,
                Severity::Medium => metrics.medium_count += 1,
                Severity::Low => metrics.low_count += 1,
                Severity::Informational => metrics.informational_count += 1,
            }
            confidence_total += u64::from(finding.confidence.min(100));
            *metrics
                .findings_by_rule
                .entry(finding.rule_id.clone())
                .or_default() += 1;
        }

        if !findings.is_empty() {
            metrics.average_confidence = Some(confidence_total as f64 / findings.len() as f64);
        }
        metrics
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub report: AnalysisReport,
    pub metrics: AnalysisMetrics,
}

#[derive(Debug, Default)]
pub struct AnalysisService;

impl AnalysisService {
    pub fn analyze<F>(
        &self,
        request: &AnalysisRequest,
        mut on_progress: F,
    ) -> Result<AnalysisResult>
    where
        F: FnMut(AnalysisProgress),
    {
        reject_input_overwrite(request)?;

        let inventory_step = if request.inventory_path.is_some() {
            1
        } else {
            0
        };
        let report_step = if request.output_path.is_some() { 1 } else { 0 };
        let total_steps = 4 + inventory_step + report_step;
        let mut completed_steps = 0;

        let (mut evidence, evidence_sha256) = run_stage(
            AnalysisStage::LoadEvidence,
            total_steps,
            &mut completed_steps,
            &mut on_progress,
            || {
                importer::load_evidence_with_hash(&request.evidence_path).with_context(|| {
                    format!(
                        "Gagal mengimpor evidence dari {}",
                        request.evidence_path.display()
                    )
                })
            },
        )?;

        let inventory = match request.inventory_path.as_deref() {
            Some(path) => Some(run_stage(
                AnalysisStage::LoadInventory,
                total_steps,
                &mut completed_steps,
                &mut on_progress,
                || {
                    importer::load_driver_inventory_with_hash(path).with_context(|| {
                        format!("Gagal mengimpor inventory dari {}", path.display())
                    })
                },
            )?),
            None => {
                on_progress(AnalysisProgress {
                    stage: AnalysisStage::LoadInventory,
                    status: StageStatus::Skipped,
                    step: completed_steps,
                    total_steps,
                    message: Some("Driver inventory tidak disediakan.".to_string()),
                });
                None
            }
        };

        run_stage(
            AnalysisStage::Normalize,
            total_steps,
            &mut completed_steps,
            &mut on_progress,
            || {
                normalizer::normalize_evidence(&mut evidence);
                Ok(())
            },
        )?;

        let inventory_ref = inventory.as_ref().map(|(inventory, _)| inventory);
        let findings = run_stage(
            AnalysisStage::Detect,
            total_steps,
            &mut completed_steps,
            &mut on_progress,
            || Ok(detection::analyze(&evidence, inventory_ref)),
        )?;

        let metrics = AnalysisMetrics::from_findings(&findings);
        let driver_inventory_sha256 = inventory.as_ref().map(|(_, sha256)| sha256.clone());
        let final_report = run_stage(
            AnalysisStage::BuildReport,
            total_steps,
            &mut completed_steps,
            &mut on_progress,
            || {
                Ok(report::build_report_with_provenance(
                    &evidence,
                    findings,
                    Some(evidence_sha256),
                    driver_inventory_sha256,
                ))
            },
        )?;

        if let Some(path) = request.output_path.as_deref() {
            run_stage(
                AnalysisStage::SaveReport,
                total_steps,
                &mut completed_steps,
                &mut on_progress,
                || report::save_report(&final_report, path),
            )?;
        }

        on_progress(AnalysisProgress {
            stage: AnalysisStage::Complete,
            status: StageStatus::Completed,
            step: completed_steps,
            total_steps,
            message: None,
        });

        Ok(AnalysisResult {
            report: final_report,
            metrics,
        })
    }
}

fn run_stage<T, F, O>(
    stage: AnalysisStage,
    total_steps: usize,
    completed_steps: &mut usize,
    on_progress: &mut F,
    operation: O,
) -> Result<T>
where
    F: FnMut(AnalysisProgress),
    O: FnOnce() -> Result<T>,
{
    let step = *completed_steps + 1;
    on_progress(AnalysisProgress {
        stage,
        status: StageStatus::Started,
        step,
        total_steps,
        message: None,
    });

    match operation() {
        Ok(value) => {
            *completed_steps += 1;
            on_progress(AnalysisProgress {
                stage,
                status: StageStatus::Completed,
                step,
                total_steps,
                message: None,
            });
            Ok(value)
        }
        Err(error) => {
            on_progress(AnalysisProgress {
                stage,
                status: StageStatus::Failed,
                step,
                total_steps,
                message: Some(error.to_string()),
            });
            Err(error)
        }
    }
}

fn reject_input_overwrite(request: &AnalysisRequest) -> Result<()> {
    let Some(output_path) = request.output_path.as_deref() else {
        return Ok(());
    };
    if !output_path.exists() {
        return Ok(());
    }

    let output_path = fs::canonicalize(output_path)
        .with_context(|| format!("Gagal memeriksa path output {}", output_path.display()))?;
    for (label, input_path) in [
        ("evidence", Some(request.evidence_path.as_path())),
        ("driver inventory", request.inventory_path.as_deref()),
    ] {
        let Some(input_path) = input_path.filter(|path| path.exists()) else {
            continue;
        };
        let input_path = fs::canonicalize(input_path)
            .with_context(|| format!("Gagal memeriksa path {label} {}", input_path.display()))?;
        if paths_equal(&output_path, &input_path) {
            anyhow::bail!("Path output tidak boleh menimpa file {label}");
        }
    }
    Ok(())
}

fn paths_equal(left: &Path, right: &Path) -> bool {
    #[cfg(windows)]
    {
        let left = left.to_string_lossy();
        let right = right.to_string_lossy();
        left.eq_ignore_ascii_case(right.as_ref())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}
