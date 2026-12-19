//! Baseline storage and loading.

use crate::models::DriverInventory;

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug)]
pub enum BaselineError {
    Io(io::Error),
    Json(serde_json::Error),
    UnsupportedSchema(u32),
}

impl fmt::Display for BaselineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => {
                write!(f, "Baseline file error: {error}")
            }

            Self::Json(error) => {
                write!(f, "Baseline JSON invalid: {error}")
            }

            Self::UnsupportedSchema(version) => {
                write!(f, "Baseline schema version tidak didukung: {version}")
            }
        }
    }
}

impl Error for BaselineError {}

impl From<io::Error> for BaselineError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for BaselineError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

/// Menyimpan inventaris sebagai baseline JSON.
pub fn save_baseline(path: &Path, inventory: &DriverInventory) -> Result<(), BaselineError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let json = serde_json::to_vec_pretty(inventory)?;

    fs::write(path, json)?;

    Ok(())
}

/// Membaca baseline JSON.
pub fn load_baseline(path: &Path) -> Result<DriverInventory, BaselineError> {
    let bytes = fs::read(path)?;

    let inventory: DriverInventory = serde_json::from_slice(&bytes)?;

    if inventory.schema_version != 1 {
        return Err(BaselineError::UnsupportedSchema(inventory.schema_version));
    }

    Ok(inventory)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::models::{DriverInventory, HostInfo};

    #[test]
    fn create_and_load_baseline() {
        let temp_dir = std::env::temp_dir();

        let path = temp_dir.join("windows_kernel_research_test_baseline.json");

        let inventory = DriverInventory::new(
            "2026-12-14T00:00:00Z".to_string(),
            HostInfo {
                computer_name: "LAB-PC".to_string(),
                os_caption: "Windows Test".to_string(),
                os_version: "10.0".to_string(),
                os_build: "00000".to_string(),
                architecture: "64-bit".to_string(),
            },
            Vec::new(),
        );

        save_baseline(&path, &inventory).unwrap();

        let loaded = load_baseline(&path).unwrap();

        assert_eq!(loaded.schema_version, 1);
        assert_eq!(loaded.driver_count(), 0);

        let _ = std::fs::remove_file(path);
    }
}
