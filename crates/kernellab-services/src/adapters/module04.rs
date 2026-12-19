//! Adapter for `module-04-driver-integrity`.

use driver_analyzer::DriverInventory;
use kernellab_contracts::{FindingRecord, FindingSource};
use uuid::Uuid;

use super::driver_analyzer as driver_adapter;

/// Runs the module-04 integrity rules and maps the output.
///
/// `baseline` is required: comparing against an empty inventory would mark
/// every installed driver as newly added.
pub fn analyze(
    current: &DriverInventory,
    baseline: &DriverInventory,
    job_id: Option<Uuid>,
) -> Vec<FindingRecord> {
    let legacy = module_04_driver_integrity::analyze_integrity(current, baseline);

    driver_adapter::findings(legacy, FindingSource::DriverIntegrity, job_id)
}
