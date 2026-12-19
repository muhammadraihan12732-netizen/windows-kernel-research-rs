use driver_analyzer::baseline::BaselineError;
use driver_analyzer::{load_baseline, save_baseline, DriverInventory};
use std::path::Path;

pub fn save_integrity_baseline(
    path: &Path,
    inventory: &DriverInventory,
) -> Result<(), BaselineError> {
    save_baseline(path, inventory)
}

pub fn load_integrity_baseline(path: &Path) -> Result<DriverInventory, BaselineError> {
    load_baseline(path)
}
