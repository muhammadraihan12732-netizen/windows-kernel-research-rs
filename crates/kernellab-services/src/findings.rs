//! In-memory finding store with filtering and analyst workflow updates.

use std::sync::RwLock;

use kernellab_contracts::{FindingRecord, FindingSource, FindingStatus, Severity, SeverityCounts};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use kernellab_contracts::AppError;

/// Filter accepted from the UI.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FindingFilter {
    pub severity: Option<Severity>,
    pub source: Option<FindingSource>,
    pub status: Option<FindingStatus>,
    pub search: Option<String>,
    /// 0 means no limit.
    pub limit: usize,
}

impl FindingFilter {
    fn matches(&self, finding: &FindingRecord) -> bool {
        if self.severity.is_some_and(|value| value != finding.severity) {
            return false;
        }
        if self.source.is_some_and(|value| value != finding.source) {
            return false;
        }
        if self.status.is_some_and(|value| value != finding.status) {
            return false;
        }

        match self.search.as_deref().map(str::trim) {
            Some(term) if !term.is_empty() => {
                let term = term.to_ascii_lowercase();
                let haystack = [
                    finding.rule_id.as_str(),
                    finding.title.as_str(),
                    finding.description.as_str(),
                    finding.related_driver.as_deref().unwrap_or_default(),
                ]
                .join(" ")
                .to_ascii_lowercase();
                haystack.contains(&term)
            }
            _ => true,
        }
    }
}

#[derive(Default)]
pub struct FindingsService {
    findings: RwLock<Vec<FindingRecord>>,
}

fn fingerprint(finding: &FindingRecord) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}",
        finding.source.as_str(),
        finding.rule_id,
        finding.title,
        finding
            .related_pid
            .map(|pid| pid.to_string())
            .unwrap_or_default(),
        finding.related_driver.as_deref().unwrap_or_default(),
        finding.evidence.join("\u{1f}"),
    )
}

impl FindingsService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_many<I>(&self, findings: I) -> usize
    where
        I: IntoIterator<Item = FindingRecord>,
    {
        let incoming: Vec<FindingRecord> = findings.into_iter().collect();
        let count = incoming.len();
        let mut store = self
            .findings
            .write()
            .unwrap_or_else(|error| error.into_inner());
        store.extend(incoming);
        count
    }

    /// Inserts findings while skipping records that are already present.
    ///
    /// Identity ignores the generated id, timestamp, and analyst status so a
    /// repeated analysis of the same input resolves to the existing record
    /// instead of creating duplicates. Returns the resolved records in input
    /// order; existing records keep their ids and workflow status.
    pub fn upsert_many<I>(&self, findings: I) -> Vec<FindingRecord>
    where
        I: IntoIterator<Item = FindingRecord>,
    {
        let incoming: Vec<FindingRecord> = findings.into_iter().collect();
        let mut store = self
            .findings
            .write()
            .unwrap_or_else(|error| error.into_inner());
        let mut resolved = Vec::with_capacity(incoming.len());

        for finding in incoming {
            let key = fingerprint(&finding);
            if let Some(existing) = store.iter().find(|candidate| fingerprint(candidate) == key) {
                resolved.push(existing.clone());
            } else {
                store.push(finding.clone());
                resolved.push(finding);
            }
        }

        resolved
    }

    /// Replaces all findings produced by a source while preserving other
    /// modules' records (for example, refreshing driver integrity findings).
    pub fn replace_by_source<I>(&self, source: FindingSource, findings: I) -> usize
    where
        I: IntoIterator<Item = FindingRecord>,
    {
        let incoming: Vec<FindingRecord> = findings.into_iter().collect();
        let count = incoming.len();
        let mut store = self
            .findings
            .write()
            .unwrap_or_else(|error| error.into_inner());
        store.retain(|finding| finding.source != source);
        store.extend(incoming);
        count
    }

    /// Replaces the complete store, used to hydrate persisted records at startup.
    pub fn replace_all<I>(&self, findings: I) -> usize
    where
        I: IntoIterator<Item = FindingRecord>,
    {
        let incoming: Vec<FindingRecord> = findings.into_iter().collect();
        let count = incoming.len();
        let mut store = self
            .findings
            .write()
            .unwrap_or_else(|error| error.into_inner());
        *store = incoming;
        count
    }

    /// Replaces all findings produced by a job, keeping history deterministic.
    pub fn replace_for_job<I>(&self, job_id: Uuid, findings: I) -> usize
    where
        I: IntoIterator<Item = FindingRecord>,
    {
        let incoming: Vec<FindingRecord> = findings.into_iter().collect();
        let count = incoming.len();
        let mut store = self
            .findings
            .write()
            .unwrap_or_else(|error| error.into_inner());
        store.retain(|finding| finding.job_id != Some(job_id));
        store.extend(incoming);
        count
    }

    pub fn list(&self, filter: &FindingFilter) -> Vec<FindingRecord> {
        let store = self
            .findings
            .read()
            .unwrap_or_else(|error| error.into_inner());
        let mut selected: Vec<FindingRecord> = store
            .iter()
            .filter(|finding| filter.matches(finding))
            .cloned()
            .collect();

        selected.sort_by(|left, right| {
            right
                .severity
                .cmp(&left.severity)
                .then_with(|| right.created_at.cmp(&left.created_at))
                .then_with(|| left.rule_id.cmp(&right.rule_id))
        });

        if filter.limit > 0 && selected.len() > filter.limit {
            selected.truncate(filter.limit);
        }
        selected
    }

    pub fn all(&self) -> Vec<FindingRecord> {
        self.findings
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn get(&self, id: Uuid) -> Option<FindingRecord> {
        self.findings
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .iter()
            .find(|finding| finding.id == id)
            .cloned()
    }

    pub fn update_status(
        &self,
        id: Uuid,
        status: FindingStatus,
    ) -> Result<FindingRecord, AppError> {
        let mut store = self
            .findings
            .write()
            .unwrap_or_else(|error| error.into_inner());
        let finding = store
            .iter_mut()
            .find(|finding| finding.id == id)
            .ok_or_else(|| AppError::NotFound(format!("finding {id}")))?;
        finding.status = status;
        Ok(finding.clone())
    }

    pub fn counts(&self) -> SeverityCounts {
        let store = self
            .findings
            .read()
            .unwrap_or_else(|error| error.into_inner());
        SeverityCounts::from_findings(&store)
    }

    pub fn open_count(&self) -> usize {
        self.findings
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .iter()
            .filter(|finding| finding.status == FindingStatus::Open)
            .count()
    }

    pub fn clear(&self) {
        self.findings
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(rule: &str, severity: Severity) -> FindingRecord {
        let mut finding = FindingRecord::new(rule, rule, severity, FindingSource::Ioctl);
        finding.rule_id = rule.to_string();
        finding
    }

    #[test]
    fn filters_by_severity_and_search() {
        let service = FindingsService::new();
        service.insert_many(vec![
            finding("MEM-001", Severity::High),
            finding("DRV-001", Severity::Low),
        ]);

        let filter = FindingFilter {
            severity: Some(Severity::High),
            search: Some("mem".into()),
            ..FindingFilter::default()
        };

        let results = service.list(&filter);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].rule_id, "MEM-001");
    }

    #[test]
    fn updates_status_of_known_finding() {
        let service = FindingsService::new();
        let item = finding("DRV-001", Severity::Medium);
        let id = item.id;
        service.insert_many(vec![item]);

        let updated = service
            .update_status(id, FindingStatus::Resolved)
            .expect("finding exists");

        assert_eq!(updated.status, FindingStatus::Resolved);
        assert!(service
            .update_status(Uuid::new_v4(), FindingStatus::Resolved)
            .is_err());
    }

    #[test]
    fn counts_aggregate_severity() {
        let service = FindingsService::new();
        service.insert_many(vec![
            finding("A", Severity::Critical),
            finding("B", Severity::Critical),
            finding("C", Severity::Info),
        ]);

        let counts = service.counts();

        assert_eq!(counts.critical, 2);
        assert_eq!(counts.info, 1);
        assert_eq!(counts.total, 3);
    }

    #[test]
    fn upsert_many_deduplicates_and_preserves_workflow_status() {
        let service = FindingsService::new();
        let mut first = finding("RULE-IOCTL-001", Severity::High);
        first.evidence = vec!["raw=0x80002003".into()];
        let id = service.upsert_many(vec![first.clone()])[0].id;
        service
            .update_status(id, FindingStatus::Acknowledged)
            .unwrap();

        let mut repeat = finding("RULE-IOCTL-001", Severity::High);
        repeat.evidence = vec!["raw=0x80002003".into()];
        let resolved = service.upsert_many(vec![repeat]);

        assert_eq!(resolved[0].id, id);
        assert_eq!(resolved[0].status, FindingStatus::Acknowledged);
        assert_eq!(service.all().len(), 1);
    }

    #[test]
    fn replace_by_source_only_replaces_matching_source() {
        let service = FindingsService::new();
        service.insert_many(vec![finding("DRV-001", Severity::Medium)]);
        let mut updated = finding("DRV-001", Severity::High);
        updated.source = FindingSource::DriverIntegrity;

        service.replace_by_source(FindingSource::DriverIntegrity, vec![updated]);

        let all = service.all();
        assert_eq!(all.len(), 2);
        assert!(all
            .iter()
            .any(|item| item.source == FindingSource::DriverIntegrity));
        assert!(all.iter().any(|item| item.source == FindingSource::Ioctl));
    }

    #[test]
    fn replace_all_hydrates_records() {
        let service = FindingsService::new();
        let hydrated = vec![finding("MEM-001", Severity::High)];
        let expected_id = hydrated[0].id;

        service.replace_all(hydrated);

        assert_eq!(service.all().len(), 1);
        assert_eq!(service.all()[0].id, expected_id);
    }
}
