//! Memory forensics orchestration built on the existing module-05 service.

use std::path::PathBuf;
use std::sync::RwLock;

use kernellab_contracts::{AppError, MemoryAnalysisView};
use module_05_memory_forensics::analysis::{AnalysisProgress, AnalysisRequest, AnalysisService};
use uuid::Uuid;

use crate::adapters::module05 as adapter;

/// Request accepted by the desktop memory analysis command.
#[derive(Debug, Clone)]
pub struct MemoryAnalysisRequest {
    pub evidence_path: PathBuf,
    pub inventory_path: Option<PathBuf>,
    pub output_path: Option<PathBuf>,
}

#[derive(Default)]
pub struct MemoryForensicsService {
    last: RwLock<Option<MemoryAnalysisView>>,
}

impl MemoryForensicsService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs the analysis synchronously. The caller owns the thread and decides
    /// how progress is surfaced (for example, as Tauri events).
    pub fn analyze_blocking<F>(
        &self,
        request: &MemoryAnalysisRequest,
        job_id: Option<Uuid>,
        mut on_progress: F,
    ) -> Result<MemoryAnalysisView, AppError>
    where
        F: FnMut(&AnalysisProgress),
    {
        if !request.evidence_path.is_file() {
            return Err(AppError::NotFound(format!(
                "evidence file {}",
                request.evidence_path.display()
            )));
        }

        let legacy_request = AnalysisRequest {
            evidence_path: request.evidence_path.clone(),
            inventory_path: request.inventory_path.clone(),
            output_path: request.output_path.clone(),
        };

        let service = AnalysisService;
        let result = service
            .analyze(&legacy_request, |progress| on_progress(&progress))
            .map_err(|error| AppError::Analysis(error.to_string()))?;

        let view = adapter::analysis_view(&result.report, job_id);
        self.last
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .replace(view.clone());
        Ok(view)
    }

    pub fn last(&self) -> Option<MemoryAnalysisView> {
        self.last
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn sample_evidence() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../module-05-memory-forensics/data/sample_evidence.json")
    }

    #[test]
    fn analyzes_sample_evidence_and_reports_progress() {
        let service = MemoryForensicsService::new();
        let request = MemoryAnalysisRequest {
            evidence_path: sample_evidence(),
            inventory_path: None,
            output_path: None,
        };
        let mut stages = 0;

        let view = service
            .analyze_blocking(&request, None, |_| stages += 1)
            .expect("analysis succeeds");

        assert!(stages > 0);
        assert!(!view.case_id.is_empty());
        assert_eq!(view.summary.finding_count, view.findings.len());
        assert!(service.last().is_some());
    }

    #[test]
    fn rejects_missing_evidence() {
        let service = MemoryForensicsService::new();
        let request = MemoryAnalysisRequest {
            evidence_path: PathBuf::from("__missing_evidence__.json"),
            inventory_path: None,
            output_path: None,
        };

        assert!(service.analyze_blocking(&request, None, |_| {}).is_err());
    }
}
