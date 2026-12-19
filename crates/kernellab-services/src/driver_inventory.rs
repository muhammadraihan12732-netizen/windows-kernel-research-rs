//! Driver inventory collection, import, baseline storage, and comparison.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use driver_analyzer::{
    collect_windows, load_baseline, save_baseline, CollectorError, DriverInventory,
};
use kernellab_contracts::{
    AppError, BaselineDiffSummary, DriverInventoryView, FindingRecord, FindingSource,
};
use uuid::Uuid;

use crate::adapters::driver_analyzer as adapter;

/// Upper bound that matches the module-05 importer.
const MAX_INVENTORY_BYTES: u64 = 256 * 1024 * 1024;
const MAX_DRIVER_RECORDS: usize = 100_000;

#[derive(Default)]
pub struct DriverInventoryService {
    current: RwLock<Option<DriverInventory>>,
    baseline: RwLock<Option<DriverInventory>>,
}

impl DriverInventoryService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Collects the live inventory through read-only CIM.
    pub async fn collect(&self) -> Result<DriverInventoryView, AppError> {
        let inventory = tokio::task::spawn_blocking(collect_windows)
            .await
            .map_err(crate::join_error)?
            .map_err(map_collector_error)?;

        validate_inventory(&inventory)?;
        let view = adapter::inventory_view(&inventory);
        self.set_current(inventory);
        Ok(view)
    }

    /// Imports an inventory JSON file produced elsewhere.
    pub async fn import(&self, path: PathBuf) -> Result<DriverInventoryView, AppError> {
        let inventory = tokio::task::spawn_blocking(move || read_inventory(&path))
            .await
            .map_err(crate::join_error)??;

        validate_inventory(&inventory)?;
        let view = adapter::inventory_view(&inventory);
        self.set_current(inventory);
        Ok(view)
    }

    /// Saves the current inventory as the baseline file.
    pub async fn save_baseline(&self, path: PathBuf) -> Result<DriverInventoryView, AppError> {
        let inventory = self
            .current_raw()
            .ok_or_else(|| AppError::NotFound("current driver inventory".to_string()))?;
        let stored = inventory.clone();

        tokio::task::spawn_blocking(move || save_baseline(&path, &stored))
            .await
            .map_err(crate::join_error)?
            .map_err(|error| AppError::Io(std::io::Error::other(error.to_string())))?;

        let view = adapter::inventory_view(&inventory);
        self.baseline
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .replace(inventory);
        Ok(view)
    }

    /// Loads a baseline file into memory.
    pub async fn load_baseline(&self, path: PathBuf) -> Result<DriverInventoryView, AppError> {
        let inventory = tokio::task::spawn_blocking(move || load_baseline(&path))
            .await
            .map_err(crate::join_error)?
            .map_err(|error| AppError::InvalidInput(error.to_string()))?;

        validate_inventory(&inventory)?;
        let view = adapter::inventory_view(&inventory);
        self.baseline
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .replace(inventory);
        Ok(view)
    }

    /// Compares current inventory against the loaded baseline (module 04 rules).
    pub fn compare(&self) -> Result<Vec<FindingRecord>, AppError> {
        let current = self
            .current_raw()
            .ok_or_else(|| AppError::NotFound("current driver inventory".to_string()))?;
        let baseline = self
            .baseline_raw()
            .ok_or_else(|| AppError::NotFound("driver baseline".to_string()))?;

        Ok(adapter::findings(
            module_04_driver_integrity::analyze_integrity(&current, &baseline),
            FindingSource::DriverIntegrity,
            None,
        ))
    }

    pub fn diff(&self) -> Option<BaselineDiffSummary> {
        let current = self.current_raw()?;
        let baseline = self.baseline_raw()?;

        let mut added = 0;
        let mut changed = 0;
        for driver in &current.drivers {
            match baseline
                .drivers
                .iter()
                .find(|candidate| candidate.name.eq_ignore_ascii_case(&driver.name))
            {
                Some(previous) => {
                    if !driver.sha256.eq(&previous.sha256)
                        || !driver.path_name.eq_ignore_ascii_case(&previous.path_name)
                        || !driver.start_mode.eq_ignore_ascii_case(&previous.start_mode)
                    {
                        changed += 1;
                    }
                }
                None => added += 1,
            }
        }

        let removed = baseline
            .drivers
            .iter()
            .filter(|previous| {
                !current
                    .drivers
                    .iter()
                    .any(|driver| driver.name.eq_ignore_ascii_case(&previous.name))
            })
            .count();

        Some(BaselineDiffSummary {
            current_count: current.driver_count(),
            baseline_count: baseline.driver_count(),
            added,
            removed,
            changed,
        })
    }

    /// Replaces the live inventory (used after integrity enrichment).
    pub fn set_current(&self, inventory: DriverInventory) {
        self.current
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .replace(inventory);
    }

    pub fn current_raw(&self) -> Option<DriverInventory> {
        self.current
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn baseline_raw(&self) -> Option<DriverInventory> {
        self.baseline
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn current_view(&self) -> Option<DriverInventoryView> {
        self.current_raw().as_ref().map(adapter::inventory_view)
    }

    pub fn baseline_view(&self) -> Option<DriverInventoryView> {
        self.baseline_raw().as_ref().map(adapter::inventory_view)
    }

    /// Loads the committed demo fixtures when available.
    pub async fn import_demo(&self, path: PathBuf) -> Result<DriverInventoryView, AppError> {
        self.import(path).await
    }
}

fn read_inventory(path: &Path) -> Result<DriverInventory, AppError> {
    let metadata = fs::metadata(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            AppError::NotFound(format!("driver inventory {}", path.display()))
        } else {
            AppError::Io(error)
        }
    })?;
    if metadata.len() > MAX_INVENTORY_BYTES {
        return Err(AppError::InvalidInput(format!(
            "driver inventory {} exceeds {} bytes",
            path.display(),
            MAX_INVENTORY_BYTES
        )));
    }

    let bytes = fs::read(path).map_err(AppError::Io)?;
    serde_json::from_slice(&bytes).map_err(AppError::Serialization)
}

fn validate_inventory(inventory: &DriverInventory) -> Result<(), AppError> {
    if inventory.schema_version != 1 {
        return Err(AppError::Unsupported(format!(
            "driver inventory schema version {}",
            inventory.schema_version
        )));
    }
    if inventory.host.computer_name.trim().is_empty() && inventory.host.os_caption.trim().is_empty()
    {
        return Err(AppError::InvalidInput(
            "driver inventory host identity is missing".to_string(),
        ));
    }
    if inventory.drivers.len() > MAX_DRIVER_RECORDS {
        return Err(AppError::InvalidInput(format!(
            "driver inventory contains more than {MAX_DRIVER_RECORDS} records"
        )));
    }
    if inventory
        .drivers
        .iter()
        .any(|driver| driver.name.trim().is_empty())
    {
        return Err(AppError::InvalidInput(
            "driver inventory contains an entry without a name".to_string(),
        ));
    }
    Ok(())
}

fn map_collector_error(error: CollectorError) -> AppError {
    match error {
        CollectorError::UnsupportedPlatform => AppError::Unsupported(
            "driver collection requires Windows CIM (Win32_SystemDriver)".to_string(),
        ),
        CollectorError::ProcessStart(source) => AppError::Io(source),
        CollectorError::ProcessFailed { code, stderr } => AppError::Analysis(format!(
            "PowerShell CIM collection failed (exit {code:?}): {stderr}"
        )),
        CollectorError::InvalidJson(source) => AppError::Serialization(source),
        CollectorError::InvalidPayload(message) => {
            AppError::Analysis(format!("invalid CIM payload: {message}"))
        }
    }
}

/// Builds FindingRecord values for imported inventory (unused placeholder kept
/// so callers can attach job identifiers without duplicating mapping logic).
pub fn attach_job(findings: Vec<FindingRecord>, job_id: Option<Uuid>) -> Vec<FindingRecord> {
    findings
        .into_iter()
        .map(|mut finding| {
            finding.job_id = job_id;
            finding
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_inventory_shapes() {
        let mut inventory = DriverInventory::new(
            "2026-01-01T00:00:00Z".into(),
            driver_analyzer::HostInfo {
                computer_name: "LAB".into(),
                os_caption: "Windows".into(),
                os_version: "10".into(),
                os_build: "1".into(),
                architecture: "64-bit".into(),
            },
            Vec::new(),
        );

        assert!(validate_inventory(&inventory).is_ok());

        inventory.schema_version = 99;
        assert!(validate_inventory(&inventory).is_err());
    }

    #[test]
    fn diff_detects_added_and_removed_drivers() {
        let service = DriverInventoryService::new();
        let host = driver_analyzer::HostInfo {
            computer_name: "LAB".into(),
            os_caption: "Windows".into(),
            os_version: "10".into(),
            os_build: "1".into(),
            architecture: "64-bit".into(),
        };
        let driver = |name: &str| driver_analyzer::DriverRecord {
            name: name.into(),
            display_name: name.into(),
            state: "Stopped".into(),
            start_mode: "Manual".into(),
            path_name: String::new(),
            image_path: None,
            image_exists: None,
            service_type: "Kernel Driver".into(),
            started: None,
            start_name: String::new(),
            error_control: String::new(),
            description: String::new(),
            sha256: None,
            signature_status: None,
            signer_subject: None,
            signer_thumbprint: None,
        };

        service.set_current(DriverInventory::new(
            "now".into(),
            host.clone(),
            vec![driver("alpha"), driver("beta")],
        ));
        service
            .baseline
            .write()
            .unwrap()
            .replace(DriverInventory::new(
                "before".into(),
                host,
                vec![driver("alpha")],
            ));

        let diff = service.diff().expect("diff available");
        assert_eq!(diff.added, 1);
        assert_eq!(diff.removed, 0);
        assert_eq!(diff.current_count, 2);
    }
}
