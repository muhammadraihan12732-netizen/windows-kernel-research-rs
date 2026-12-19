//! Driver integrity enrichment and baseline comparison.

use driver_analyzer::DriverInventory;
use kernellab_contracts::{AppError, FindingRecord};
use uuid::Uuid;

use crate::adapters::module04;

#[derive(Default)]
pub struct IntegrityService;

impl IntegrityService {
    /// Computes SHA-256 and (optionally) Authenticode status for every driver.
    ///
    /// The operation runs on Tokio's blocking pool because hashing is CPU and
    /// disk bound. It never loads or modifies a driver.
    pub async fn enrich(
        &self,
        inventory: DriverInventory,
        verify_signatures: bool,
    ) -> Result<DriverInventory, AppError> {
        let enriched = tokio::task::spawn_blocking(move || {
            let mut inventory = inventory;
            module_04_driver_integrity::enrich_inventory(&mut inventory, verify_signatures)
                .map_err(|error| AppError::Analysis(error.to_string()))?;
            Ok::<DriverInventory, AppError>(inventory)
        })
        .await
        .map_err(crate::join_error)??;

        Ok(enriched)
    }

    /// Runs module-04 integrity rules against a baseline.
    pub fn analyze(
        &self,
        current: &DriverInventory,
        baseline: &DriverInventory,
        job_id: Option<Uuid>,
    ) -> Vec<FindingRecord> {
        module04::analyze(current, baseline, job_id)
    }
}
