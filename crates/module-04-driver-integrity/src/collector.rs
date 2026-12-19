use driver_analyzer::{CollectorError, DriverInventory};

pub fn collect_windows() -> Result<DriverInventory, CollectorError> {
    driver_analyzer::collect_windows()
}
