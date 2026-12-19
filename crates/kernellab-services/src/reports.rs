//! Report generation (JSON and self-contained HTML).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use chrono::Utc;
use kernellab_contracts::{
    score_interpretation, AppError, FindingRecord, ReportFormat, ReportProvenance, ReportRecord,
};
use uuid::Uuid;

#[derive(Default)]
pub struct ReportsService {
    reports: RwLock<Vec<ReportRecord>>,
}

impl ReportsService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds a report from findings and writes it to `output_dir`.
    pub fn generate(
        &self,
        case_id: &str,
        findings: Vec<FindingRecord>,
        format: ReportFormat,
        output_dir: &Path,
    ) -> Result<ReportRecord, AppError> {
        let case_id = case_id.trim();
        if case_id.is_empty() {
            return Err(AppError::InvalidInput(
                "case_id must not be empty".to_string(),
            ));
        }

        let overall_score = findings
            .iter()
            .fold(0u32, |total, finding| {
                total.saturating_add(finding.score_contribution())
            })
            .min(100);

        let report = ReportRecord {
            id: Uuid::new_v4(),
            job_id: None,
            case_id: case_id.to_string(),
            format,
            generated_at: Utc::now(),
            overall_score,
            score_interpretation: score_interpretation(overall_score).to_string(),
            findings,
            provenance: ReportProvenance {
                tool_version: env!("CARGO_PKG_VERSION").to_string(),
                evidence_sha256: None,
                driver_inventory_sha256: None,
            },
            disclaimer: ReportRecord::DISCLAIMER.to_string(),
        };

        write_report(&report, output_dir)?;

        let mut reports = self
            .reports
            .write()
            .unwrap_or_else(|error| error.into_inner());
        reports.insert(0, report.clone());
        Ok(report)
    }

    pub fn list(&self) -> Vec<ReportRecord> {
        self.reports
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    /// Replaces the in-memory store with persisted reports at startup.
    pub fn hydrate<I>(&self, reports: I)
    where
        I: IntoIterator<Item = ReportRecord>,
    {
        let mut incoming: Vec<ReportRecord> = reports.into_iter().collect();
        incoming.sort_by(|left, right| right.generated_at.cmp(&left.generated_at));
        let mut store = self
            .reports
            .write()
            .unwrap_or_else(|error| error.into_inner());
        *store = incoming;
    }

    pub fn set_provenance(
        &self,
        id: Uuid,
        evidence_sha256: Option<String>,
        driver_inventory_sha256: Option<String>,
    ) -> Option<ReportRecord> {
        let mut reports = self
            .reports
            .write()
            .unwrap_or_else(|error| error.into_inner());
        let report = reports.iter_mut().find(|report| report.id == id)?;
        report.provenance.evidence_sha256 = evidence_sha256;
        report.provenance.driver_inventory_sha256 = driver_inventory_sha256;
        Some(report.clone())
    }
}

fn write_report(report: &ReportRecord, output_dir: &Path) -> Result<PathBuf, AppError> {
    fs::create_dir_all(output_dir).map_err(AppError::Io)?;

    let filename = format!(
        "{}-{}.{}",
        sanitize(&report.case_id),
        report.generated_at.format("%Y%m%d-%H%M%S"),
        report.format.extension()
    );
    let path = output_dir.join(filename);

    match report.format {
        ReportFormat::Json => {
            let bytes = serde_json::to_vec_pretty(report)?;
            fs::write(&path, bytes).map_err(AppError::Io)?;
        }
        ReportFormat::Html => {
            fs::write(&path, render_html(report)).map_err(AppError::Io)?;
        }
    }

    Ok(path)
}

fn sanitize(value: &str) -> String {
    let sanitized: String = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    if sanitized.is_empty() {
        "report".to_string()
    } else {
        sanitized
    }
}

fn escape(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            other => output.push(other),
        }
    }
    output
}

fn render_html(report: &ReportRecord) -> String {
    let mut rows = String::new();
    for finding in &report.findings {
        rows.push_str(&format!(
            "<tr><td><code>{}</code></td><td><span class=\"sev {}\">{}</span></td>\
             <td>{}</td><td>{}</td><td>{}</td></tr>",
            escape(&finding.rule_id),
            escape(finding.severity.as_str()),
            escape(finding.severity.as_str()),
            escape(&finding.title),
            escape(&finding.description),
            escape(finding.related_driver.as_deref().unwrap_or("-")),
        ));
    }

    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>KernelLab report {case}</title><style>\
body{{background:#080d16;color:#dfe8f5;font-family:Segoe UI,system-ui,sans-serif;margin:32px}}\
h1{{font-size:22px}} code{{color:#55d6e8}}\
table{{border-collapse:collapse;width:100%;margin-top:24px}}\
th,td{{border-bottom:1px solid #202d3e;padding:8px;text-align:left;font-size:13px;vertical-align:top}}\
.sev{{padding:2px 8px;border-radius:999px;background:#16233a}}\
.critical{{background:#44121d;color:#ff7c87}}.high{{background:#3d2412;color:#f2b866}}\
.medium{{background:#12303d;color:#55d6e8}}.low{{background:#123326;color:#66d9a4}}\
.info{{background:#1a2436;color:#9fb3cc}}\
.muted{{color:#8fa3bd}}.disclaimer{{margin-top:28px;padding:12px;border:1px solid #202d3e;border-radius:8px}}\
</style></head><body>\
<h1>Windows Kernel Research &amp; Forensics — {case}</h1>\
<p class=\"muted\">Generated {generated} · Score {score} ({interpretation})</p>\
<table><thead><tr><th>Rule</th><th>Severity</th><th>Title</th><th>Description</th><th>Driver</th></tr></thead>\
<tbody>{rows}</tbody></table>\
<p class=\"disclaimer\">{disclaimer}</p></body></html>",
        case = escape(&report.case_id),
        generated = escape(&report.generated_at.to_rfc3339()),
        score = report.overall_score,
        interpretation = escape(&report.score_interpretation),
        rows = rows,
        disclaimer = escape(&report.disclaimer),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernellab_contracts::{FindingRecord, FindingSource, Severity};

    fn temp_dir() -> PathBuf {
        std::env::temp_dir().join(format!("kernellab-reports-{}", Uuid::new_v4()))
    }

    #[test]
    fn writes_json_and_html_reports() {
        let service = ReportsService::new();
        let findings = vec![FindingRecord::new(
            "TEST-001",
            "Synthetic <script>",
            Severity::High,
            FindingSource::Ioctl,
        )];
        let dir = temp_dir();

        let json = service
            .generate("CASE-1", findings.clone(), ReportFormat::Json, &dir)
            .unwrap();
        let html = service
            .generate("CASE-1", findings, ReportFormat::Html, &dir)
            .unwrap();

        assert_eq!(json.findings.len(), 1);
        assert_eq!(service.list().len(), 2);

        let html_body = render_html(&html);
        assert!(html_body.contains("&lt;script&gt;"));
        assert!(!html_body.contains("<script>"));

        let _ = fs::remove_dir_all(dir);
    }
}
