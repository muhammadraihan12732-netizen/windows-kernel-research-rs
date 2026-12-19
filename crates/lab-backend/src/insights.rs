use crate::api::{list_modules, AppState};
use module_05_memory_forensics::correlation::find_unlinked_processes;
use module_05_memory_forensics::detection;
use module_05_memory_forensics::models::{
    AnalysisReport, DriverInventory, Finding, ForensicEvidence, ProcessRecord, Severity,
};
use module_05_memory_forensics::{report, scoring};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

const MAX_SEARCH_HITS: usize = 60;

#[derive(Serialize)]
pub struct FindingCounts {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub informational: usize,
    pub total: usize,
}

impl FindingCounts {
    fn from_findings(findings: &[Finding]) -> Self {
        let mut counts = Self {
            critical: 0,
            high: 0,
            medium: 0,
            low: 0,
            informational: 0,
            total: findings.len(),
        };
        for finding in findings {
            match &finding.severity {
                Severity::Critical => counts.critical += 1,
                Severity::High => counts.high += 1,
                Severity::Medium => counts.medium += 1,
                Severity::Low => counts.low += 1,
                Severity::Informational => counts.informational += 1,
            }
        }
        counts
    }
}

#[derive(Serialize)]
pub struct FindingsResponse {
    pub case_id: String,
    pub overall_score: u32,
    pub score_interpretation: String,
    pub counts: FindingCounts,
    pub filtered_count: usize,
    pub total_count: usize,
    pub findings: Vec<Finding>,
}

#[derive(Serialize)]
pub struct NamedCount {
    pub name: String,
    pub count: usize,
}

#[derive(Serialize)]
pub struct ProcessNode {
    pub pid: u64,
    pub ppid: Option<u64>,
    pub name: String,
    pub image_path: Option<String>,
    pub source: String,
    pub children: Vec<ProcessNode>,
}

#[derive(Serialize)]
pub struct AnalyticsResponse {
    pub case_id: String,
    pub overall_score: u32,
    pub score_interpretation: String,
    pub severity: FindingCounts,
    pub process_sources: Vec<NamedCount>,
    pub scanned_process_sources: Vec<NamedCount>,
    pub driver_signature_status: Vec<NamedCount>,
    pub kernel_module_sources: Vec<NamedCount>,
    pub network_protocols: Vec<NamedCount>,
    pub network_states: Vec<NamedCount>,
    pub process_tree: Vec<ProcessNode>,
    pub unlinked_pids: Vec<u64>,
    pub kernel_module_bytes: u64,
    pub driver_bytes: u64,
}

#[derive(Serialize)]
pub struct SearchHit {
    pub kind: &'static str,
    pub title: String,
    pub subtitle: String,
    pub fields: Vec<String>,
}

#[derive(Serialize)]
pub struct SearchResponse {
    pub query: String,
    pub total: usize,
    pub returned: usize,
    pub truncated: bool,
    pub hits: Vec<SearchHit>,
}

pub fn analyze_evidence(evidence: &ForensicEvidence, inventory: &DriverInventory) -> Vec<Finding> {
    detection::analyze(evidence, Some(inventory))
}

fn severity_label(severity: &Severity) -> &'static str {
    match severity {
        Severity::Critical => "critical",
        Severity::High => "high",
        Severity::Medium => "medium",
        Severity::Low => "low",
        Severity::Informational => "informational",
    }
}

pub fn is_valid_severity(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "critical" | "high" | "medium" | "low" | "informational"
    )
}

fn finding_matches_query(finding: &Finding, needle: &str) -> bool {
    let mut haystack = String::new();
    haystack.push_str(&finding.rule_id);
    haystack.push(' ');
    haystack.push_str(&finding.title);
    haystack.push(' ');
    haystack.push_str(&finding.description);
    haystack.push(' ');
    haystack.push_str(&finding.recommendation);
    for item in &finding.evidence {
        haystack.push(' ');
        haystack.push_str(item);
    }
    if let Some(driver) = finding.related_driver.as_deref() {
        haystack.push(' ');
        haystack.push_str(driver);
    }
    haystack.to_lowercase().contains(needle)
}

pub fn build_findings(
    state: &AppState,
    severity: Option<&str>,
    rule: Option<&str>,
    query: Option<&str>,
) -> FindingsResponse {
    let evidence = state.evidence_snapshot();
    let inventory = state.inventory_snapshot();
    let all = analyze_evidence(evidence, inventory);
    let counts = FindingCounts::from_findings(&all);
    let score = scoring::calculate_score(&all);
    let severity_filter = severity.map(|value| value.trim().to_ascii_lowercase());
    let rule_filter = rule.map(|value| value.trim().to_ascii_lowercase());
    let needle = query.map(|value| value.trim().to_lowercase());

    let findings: Vec<Finding> = all
        .iter()
        .filter(|finding| {
            severity_filter
                .as_deref()
                .map(|wanted| severity_label(&finding.severity) == wanted)
                .unwrap_or(true)
        })
        .filter(|finding| {
            rule_filter
                .as_deref()
                .map(|wanted| finding.rule_id.eq_ignore_ascii_case(wanted))
                .unwrap_or(true)
        })
        .filter(|finding| {
            needle
                .as_deref()
                .filter(|value| !value.is_empty())
                .map(|value| finding_matches_query(finding, value))
                .unwrap_or(true)
        })
        .cloned()
        .collect();

    FindingsResponse {
        case_id: evidence.metadata.case_id.clone(),
        overall_score: score,
        score_interpretation: scoring::score_interpretation(score).to_string(),
        filtered_count: findings.len(),
        total_count: all.len(),
        counts,
        findings,
    }
}

fn count_map_to_vec(map: BTreeMap<String, usize>) -> Vec<NamedCount> {
    let mut items: Vec<NamedCount> = map
        .into_iter()
        .map(|(name, count)| NamedCount { name, count })
        .collect();
    items.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.name.cmp(&right.name))
    });
    items
}

fn count_field<'a, I>(items: I) -> Vec<NamedCount>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut map = BTreeMap::new();
    for item in items {
        *map.entry(item.to_string()).or_insert(0) += 1;
    }
    count_map_to_vec(map)
}

fn process_node(
    process: &ProcessRecord,
    processes: &[ProcessRecord],
    visited: &mut HashSet<u64>,
) -> ProcessNode {
    visited.insert(process.pid);
    let mut children: Vec<&ProcessRecord> = processes
        .iter()
        .filter(|candidate| {
            candidate.ppid == Some(process.pid)
                && candidate.pid != process.pid
                && !visited.contains(&candidate.pid)
        })
        .collect();
    children.sort_by_key(|child| child.pid);
    let children = children
        .into_iter()
        .map(|child| process_node(child, processes, visited))
        .collect();

    ProcessNode {
        pid: process.pid,
        ppid: process.ppid,
        name: process.name.clone(),
        image_path: process.image_path.clone(),
        source: process.source.clone(),
        children,
    }
}

fn build_process_tree(processes: &[ProcessRecord]) -> Vec<ProcessNode> {
    let known_pids: HashSet<u64> = processes.iter().map(|process| process.pid).collect();
    let mut roots: Vec<&ProcessRecord> = processes
        .iter()
        .filter(|process| match process.ppid {
            None => true,
            Some(ppid) => ppid == 0 || ppid == process.pid || !known_pids.contains(&ppid),
        })
        .collect();
    roots.sort_by_key(|process| process.pid);

    let mut visited = HashSet::new();
    roots
        .into_iter()
        .map(|root| process_node(root, processes, &mut visited))
        .collect()
}

pub fn build_analytics(state: &AppState) -> AnalyticsResponse {
    let evidence = state.evidence_snapshot();
    let findings = analyze_evidence(evidence, state.inventory_snapshot());
    let counts = FindingCounts::from_findings(&findings);
    let score = scoring::calculate_score(&findings);

    let process_sources = count_field(evidence.processes.iter().map(|item| item.source.as_str()));
    let scanned_process_sources = count_field(
        evidence
            .scanned_processes
            .iter()
            .map(|item| item.source.as_str()),
    );
    let driver_signature_status = count_field(
        evidence
            .drivers
            .iter()
            .map(|driver| driver.signature_status.as_deref().unwrap_or("not supplied")),
    );
    let kernel_module_sources = count_field(
        evidence
            .kernel_modules
            .iter()
            .map(|item| item.source.as_str()),
    );
    let network_protocols = count_field(
        evidence
            .network_connections
            .iter()
            .map(|item| item.protocol.as_str()),
    );
    let network_states = count_field(
        evidence
            .network_connections
            .iter()
            .map(|item| item.state.as_deref().unwrap_or("unknown")),
    );

    let kernel_module_bytes = evidence
        .kernel_modules
        .iter()
        .filter_map(|module| module.size)
        .fold(0u64, u64::saturating_add);
    let driver_bytes = evidence
        .drivers
        .iter()
        .filter_map(|driver| driver.size)
        .fold(0u64, u64::saturating_add);

    AnalyticsResponse {
        case_id: evidence.metadata.case_id.clone(),
        overall_score: score,
        score_interpretation: scoring::score_interpretation(score).to_string(),
        severity: counts,
        process_sources,
        scanned_process_sources,
        driver_signature_status,
        kernel_module_sources,
        network_protocols,
        network_states,
        process_tree: build_process_tree(&evidence.processes),
        unlinked_pids: find_unlinked_processes(evidence),
        kernel_module_bytes,
        driver_bytes,
    }
}

fn push_hit(hits: &mut Vec<SearchHit>, total: &mut usize, hit: SearchHit) {
    *total += 1;
    if hits.len() < MAX_SEARCH_HITS {
        hits.push(hit);
    }
}

fn push_if_match<F>(
    hits: &mut Vec<SearchHit>,
    total: &mut usize,
    needle: &str,
    fields: &[(&str, Option<&str>)],
    make_hit: F,
) where
    F: FnOnce(Vec<String>) -> SearchHit,
{
    let matched: Vec<String> = fields
        .iter()
        .filter(|(_, value)| {
            value
                .map(|value| value.to_lowercase().contains(needle))
                .unwrap_or(false)
        })
        .map(|(name, _)| (*name).to_string())
        .collect();
    if matched.is_empty() {
        return;
    }
    push_hit(hits, total, make_hit(matched));
}

pub fn search_evidence(state: &AppState, raw_query: &str) -> SearchResponse {
    let query = raw_query.trim().to_string();
    let needle = query.to_lowercase();
    let evidence = state.evidence_snapshot();
    let mut hits = Vec::new();
    let mut total = 0usize;

    for process in &evidence.processes {
        let pid = process.pid.to_string();
        push_if_match(
            &mut hits,
            &mut total,
            &needle,
            &[
                ("pid", Some(pid.as_str())),
                ("name", Some(process.name.as_str())),
                ("image_path", process.image_path.as_deref()),
                ("command_line", process.command_line.as_deref()),
                ("source", Some(process.source.as_str())),
            ],
            |fields| SearchHit {
                kind: "process",
                title: process.name.clone(),
                subtitle: format!("PID {} · {}", process.pid, process.source),
                fields,
            },
        );
    }

    for process in &evidence.scanned_processes {
        let pid = process.pid.to_string();
        push_if_match(
            &mut hits,
            &mut total,
            &needle,
            &[
                ("pid", Some(pid.as_str())),
                ("name", Some(process.name.as_str())),
                ("image_path", process.image_path.as_deref()),
                ("command_line", process.command_line.as_deref()),
                ("source", Some(process.source.as_str())),
            ],
            |fields| SearchHit {
                kind: "scanned_process",
                title: process.name.clone(),
                subtitle: format!("PID {} · scanned · {}", process.pid, process.source),
                fields,
            },
        );
    }

    for driver in &evidence.drivers {
        push_if_match(
            &mut hits,
            &mut total,
            &needle,
            &[
                ("name", Some(driver.name.as_str())),
                ("path", driver.path.as_deref()),
                ("sha256", driver.sha256.as_deref()),
                ("signature_status", driver.signature_status.as_deref()),
                ("source", Some(driver.source.as_str())),
            ],
            |fields| SearchHit {
                kind: "driver",
                title: driver.name.clone(),
                subtitle: format!(
                    "Driver · signature: {}",
                    driver.signature_status.as_deref().unwrap_or("not supplied")
                ),
                fields,
            },
        );
    }

    for module in &evidence.kernel_modules {
        push_if_match(
            &mut hits,
            &mut total,
            &needle,
            &[
                ("name", Some(module.name.as_str())),
                ("path", module.path.as_deref()),
                ("base_address", module.base_address.as_deref()),
                ("source", Some(module.source.as_str())),
            ],
            |fields| SearchHit {
                kind: "kernel_module",
                title: module.name.clone(),
                subtitle: format!(
                    "Kernel module · base {}",
                    module.base_address.as_deref().unwrap_or("not supplied")
                ),
                fields,
            },
        );
    }

    for connection in &evidence.network_connections {
        let local_port = connection.local_port.map(|port| port.to_string());
        let remote_port = connection.remote_port.map(|port| port.to_string());
        let pid = connection.pid.map(|pid| pid.to_string());
        let local = connection
            .local_address
            .as_deref()
            .map(|address| format!("{address}:{}", local_port.as_deref().unwrap_or("*")));
        let remote = connection
            .remote_address
            .as_deref()
            .map(|address| format!("{address}:{}", remote_port.as_deref().unwrap_or("*")));
        push_if_match(
            &mut hits,
            &mut total,
            &needle,
            &[
                ("protocol", Some(connection.protocol.as_str())),
                ("local", local.as_deref()),
                ("remote", remote.as_deref()),
                ("state", connection.state.as_deref()),
                ("pid", pid.as_deref()),
                ("source", Some(connection.source.as_str())),
            ],
            |fields| SearchHit {
                kind: "network",
                title: format!(
                    "{} {} -> {}",
                    connection.protocol,
                    local.as_deref().unwrap_or("?"),
                    remote.as_deref().unwrap_or("?")
                ),
                subtitle: format!(
                    "Network · {} · PID {}",
                    connection.state.as_deref().unwrap_or("unknown"),
                    connection
                        .pid
                        .map(|pid| pid.to_string())
                        .unwrap_or_else(|| "?".into())
                ),
                fields,
            },
        );
    }

    for module in list_modules() {
        push_if_match(
            &mut hits,
            &mut total,
            &needle,
            &[
                ("id", Some(module.id)),
                ("name", Some(module.name)),
                ("kind", Some(module.kind)),
                ("status", Some(module.status)),
                ("description", Some(module.description)),
            ],
            |fields| SearchHit {
                kind: "module",
                title: module.name.to_string(),
                subtitle: format!("Module {} · {}", module.id, module.kind),
                fields,
            },
        );
    }

    let returned = hits.len();
    SearchResponse {
        query,
        total,
        returned,
        truncated: total > returned,
        hits,
    }
}

pub fn build_report_payload(state: &AppState) -> AnalysisReport {
    let evidence = state.evidence_snapshot();
    let findings = analyze_evidence(evidence, state.inventory_snapshot());
    report::build_report(evidence, findings)
}

fn inline_markdown(value: &str) -> String {
    value
        .replace('\r', " ")
        .replace('\n', " ")
        .replace('|', "\\|")
}

pub fn render_report_markdown(report: &AnalysisReport) -> String {
    let mut out = String::new();
    out.push_str("# KernelLab Analysis Report\n\n");
    out.push_str(&format!(
        "- **Case ID:** {}\n",
        inline_markdown(&report.case_id)
    ));
    out.push_str(&format!(
        "- **Generated at:** {}\n",
        inline_markdown(&report.generated_at)
    ));
    out.push_str(&format!(
        "- **Tool version:** {}\n",
        inline_markdown(&report.tool_version)
    ));
    out.push_str(&format!(
        "- **Overall score:** {} ({})\n",
        report.overall_score,
        inline_markdown(&report.score_interpretation)
    ));
    out.push_str("- **Data source:** synthetic training evidence (read-only)\n\n");

    out.push_str("## Evidence summary\n\n");
    out.push_str("| Metric | Count |\n| --- | ---: |\n");
    out.push_str(&format!(
        "| Processes | {} |\n",
        report.evidence_summary.process_count
    ));
    out.push_str(&format!(
        "| Scanned processes | {} |\n",
        report.evidence_summary.scanned_process_count
    ));
    out.push_str(&format!(
        "| Kernel modules | {} |\n",
        report.evidence_summary.kernel_module_count
    ));
    out.push_str(&format!(
        "| Drivers | {} |\n",
        report.evidence_summary.driver_count
    ));
    out.push_str(&format!(
        "| Network connections | {} |\n",
        report.evidence_summary.network_connection_count
    ));
    out.push_str(&format!(
        "| Findings | {} |\n\n",
        report.evidence_summary.finding_count
    ));

    out.push_str(&format!("## Findings ({})\n\n", report.findings.len()));
    if report.findings.is_empty() {
        out.push_str("No findings were produced by the detection rules.\n\n");
    }
    for (index, finding) in report.findings.iter().enumerate() {
        out.push_str(&format!(
            "### {}. [{}] {} - {}\n\n",
            index + 1,
            severity_label(&finding.severity).to_ascii_uppercase(),
            inline_markdown(&finding.rule_id),
            inline_markdown(&finding.title)
        ));
        out.push_str(&format!(
            "- **Confidence:** {}%\n",
            finding.confidence.min(100)
        ));
        if let Some(pid) = finding.related_pid {
            out.push_str(&format!("- **Related PID:** {pid}\n"));
        }
        if let Some(driver) = finding.related_driver.as_deref() {
            out.push_str(&format!(
                "- **Related driver:** {}\n",
                inline_markdown(driver)
            ));
        }
        out.push_str(&format!(
            "- **Description:** {}\n",
            inline_markdown(&finding.description)
        ));
        if !finding.evidence.is_empty() {
            out.push_str("- **Evidence:**\n");
            for item in &finding.evidence {
                out.push_str(&format!("  - {}\n", inline_markdown(item)));
            }
        }
        out.push_str(&format!(
            "- **Recommendation:** {}\n\n",
            inline_markdown(&finding.recommendation)
        ));
    }

    out.push_str("---\n\n");
    out.push_str("Static, read-only analysis of bundled synthetic evidence. Findings are review indicators, not proof of compromise or vulnerability.\n");
    out
}
