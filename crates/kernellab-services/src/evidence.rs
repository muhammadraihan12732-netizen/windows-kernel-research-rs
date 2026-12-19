//! Evidence import and listing.
//!
//! Imports are read-only: the evidence file is hashed and validated but never
//! modified. Size and record limits are enforced by the module-05 importer.

use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;

use chrono::Utc;
use kernellab_contracts::{AppError, EvidenceMetadata};
use module_05_memory_forensics::importer;
use uuid::Uuid;

use crate::join_error;

#[derive(Default)]
pub struct EvidenceService {
    items: RwLock<Vec<EvidenceMetadata>>,
}

impl EvidenceService {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn import(
        &self,
        path: PathBuf,
        case_id: String,
    ) -> Result<EvidenceMetadata, AppError> {
        self.import_with_notes(path, case_id, None).await
    }

    /// Imports evidence and optionally attaches analyst notes to the metadata.
    ///
    /// Re-importing the same content resolves to the existing record by
    /// SHA-256; when notes are supplied they are attached to that record
    /// without re-reading or modifying the evidence file.
    pub async fn import_with_notes(
        &self,
        path: PathBuf,
        case_id: String,
        notes: Option<String>,
    ) -> Result<EvidenceMetadata, AppError> {
        if case_id.trim().is_empty() {
            return Err(AppError::InvalidInput(
                "case_id must not be empty".to_string(),
            ));
        }
        if !path.is_file() {
            return Err(AppError::NotFound(format!(
                "evidence file {}",
                path.display()
            )));
        }

        let case_id = case_id.trim().to_string();
        let notes = notes
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        let notes_for_import = notes.clone();
        let imported =
            tokio::task::spawn_blocking(move || import_blocking(&path, &case_id, notes_for_import))
                .await
                .map_err(join_error)??;

        let mut items = self
            .items
            .write()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(existing) = items
            .iter_mut()
            .find(|item| item.sha256.eq_ignore_ascii_case(&imported.sha256))
        {
            if let Some(notes) = notes {
                existing.notes = Some(notes);
            }
            return Ok(existing.clone());
        }
        items.insert(0, imported.clone());
        Ok(imported)
    }

    /// Registers metadata imported by another path (for example, the CLI).
    pub fn register(&self, metadata: EvidenceMetadata) {
        let mut items = self
            .items
            .write()
            .unwrap_or_else(|error| error.into_inner());
        items.retain(|item| !item.sha256.eq_ignore_ascii_case(&metadata.sha256));
        items.insert(0, metadata);
    }

    /// Replaces the in-memory store with persisted metadata at startup.
    pub fn hydrate<I>(&self, metadata: I)
    where
        I: IntoIterator<Item = EvidenceMetadata>,
    {
        let mut items: Vec<EvidenceMetadata> = metadata.into_iter().collect();
        items.sort_by(|left, right| right.imported_at.cmp(&left.imported_at));
        let mut store = self
            .items
            .write()
            .unwrap_or_else(|error| error.into_inner());
        *store = items;
    }

    pub fn list(&self) -> Vec<EvidenceMetadata> {
        self.items
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn len(&self) -> usize {
        self.items
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, id: Uuid) -> Option<EvidenceMetadata> {
        self.items
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .iter()
            .find(|item| item.id == id)
            .cloned()
    }
}

fn import_blocking(
    path: &PathBuf,
    case_id: &str,
    notes: Option<String>,
) -> Result<EvidenceMetadata, AppError> {
    let file_metadata = fs::metadata(path).map_err(AppError::Io)?;

    let (evidence, sha256) = importer::load_evidence_with_hash(path)
        .map_err(|error| AppError::Analysis(error.to_string()))?;

    let observed = evidence.metadata;
    let resolved_case = if observed.case_id.trim().is_empty() {
        case_id.to_string()
    } else {
        observed.case_id
    };
    let resolved_notes = notes.or(observed.notes);

    Ok(EvidenceMetadata {
        id: Uuid::new_v4(),
        case_id: resolved_case,
        source_file: path.to_string_lossy().into_owned(),
        operating_system: if observed.operating_system.trim().is_empty() {
            "unknown".to_string()
        } else {
            observed.operating_system
        },
        acquisition_time: observed.acquisition_time,
        analysis_tool: if observed.analysis_tool.trim().is_empty() {
            "KernelLab".to_string()
        } else {
            observed.analysis_tool
        },
        analysis_version: observed.analysis_version,
        notes: resolved_notes,
        sha256,
        size_bytes: file_metadata.len(),
        imported_at: Utc::now(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn sample_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../module-05-memory-forensics/data/sample_evidence.json")
    }

    #[tokio::test]
    async fn imports_the_sample_evidence_and_deduplicates_by_hash() {
        let service = EvidenceService::new();

        let first = service
            .import(sample_path(), "CASE-001".into())
            .await
            .expect("sample evidence imports");
        let second = service
            .import(sample_path(), "CASE-002".into())
            .await
            .expect("sample evidence imports");

        assert_eq!(first.id, second.id);
        assert_eq!(first.sha256, second.sha256);
        assert_eq!(service.len(), 1);
        assert!(!first.sha256.is_empty());
    }

    #[tokio::test]
    async fn attaches_notes_and_deduplicates_reimports() {
        let service = EvidenceService::new();
        let first = service
            .import_with_notes(
                sample_path(),
                "CASE-001".into(),
                Some("  chain of custody  ".into()),
            )
            .await
            .expect("sample evidence imports");
        assert_eq!(first.notes.as_deref(), Some("chain of custody"));

        let second = service
            .import_with_notes(
                sample_path(),
                "CASE-001".into(),
                Some("updated note".into()),
            )
            .await
            .expect("re-import resolves to existing record");
        assert_eq!(second.id, first.id);
        assert_eq!(second.notes.as_deref(), Some("updated note"));
        assert_eq!(service.len(), 1);
    }

    #[tokio::test]
    async fn rejects_missing_files_and_empty_case_ids() {
        let service = EvidenceService::new();

        assert!(service
            .import(PathBuf::from("__missing__.json"), "CASE".into())
            .await
            .is_err());
        assert!(service.import(sample_path(), "  ".into()).await.is_err());
    }
}
