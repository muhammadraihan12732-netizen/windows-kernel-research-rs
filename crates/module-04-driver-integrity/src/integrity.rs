use crate::signature::{verify_signatures, SignatureError};
use driver_analyzer::DriverInventory;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

#[derive(Debug)]
pub enum IntegrityError {
    ReadFile { path: String, source: io::Error },
    Signature(SignatureError),
}

impl fmt::Display for IntegrityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadFile { path, source } => {
                write!(f, "Could not hash driver image {path}: {source}")
            }
            Self::Signature(error) => write!(f, "{error}"),
        }
    }
}

impl Error for IntegrityError {}

impl From<SignatureError> for IntegrityError {
    fn from(value: SignatureError) -> Self {
        Self::Signature(value)
    }
}

fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        digest.update(&buffer[..bytes_read]);
    }

    Ok(format!("{:x}", digest.finalize()))
}

pub fn enrich_inventory(
    inventory: &mut DriverInventory,
    verify_signature: bool,
) -> Result<(), IntegrityError> {
    let mut paths = BTreeMap::<String, String>::new();

    for driver in &mut inventory.drivers {
        let Some(path) = driver.image_path.as_deref() else {
            driver.sha256 = None;
            driver.signature_status = None;
            driver.signer_subject = None;
            driver.signer_thumbprint = None;
            continue;
        };

        match sha256_file(Path::new(path)) {
            Ok(hash) => {
                driver.image_exists = Some(true);
                driver.sha256 = Some(hash);
                paths
                    .entry(path.to_ascii_lowercase())
                    .or_insert_with(|| path.to_string());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                driver.image_exists = Some(false);
                driver.sha256 = None;
            }
            Err(source) => {
                return Err(IntegrityError::ReadFile {
                    path: path.to_string(),
                    source,
                });
            }
        }
    }

    if !verify_signature {
        return Ok(());
    }

    let paths: Vec<String> = paths.into_values().collect();
    let signatures = verify_signatures(&paths)?;

    for driver in &mut inventory.drivers {
        let Some(path) = driver.image_path.as_deref() else {
            continue;
        };

        if let Some(signature) = signatures.get(&path.to_ascii_lowercase()) {
            driver.signature_status = Some(match &signature.error {
                Some(error) => format!("{}: {error}", signature.status),
                None => signature.status.clone(),
            });
            driver.signer_subject = signature.subject.clone();
            driver.signer_thumbprint = signature.thumbprint.clone();
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use driver_analyzer::{DriverInventory, DriverRecord, HostInfo};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_file_path() -> std::path::PathBuf {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("driver-integrity-{id}.bin"))
    }

    #[test]
    fn hashes_a_file_without_loading_it_all_at_once() {
        let path = temporary_file_path();
        std::fs::write(&path, b"integrity test").unwrap();

        let hash = sha256_file(&path).unwrap();
        assert_eq!(
            hash,
            "50ed8fcbb09b9dab27634ac6a486db38c69e02194b624635976b6aea776819f7"
        );

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn missing_image_is_marked_missing() {
        let path = temporary_file_path();
        let record = DriverRecord {
            name: "Synthetic".into(),
            display_name: "Synthetic".into(),
            state: "Stopped".into(),
            start_mode: "Manual".into(),
            path_name: path.to_string_lossy().into_owned(),
            image_path: Some(path.to_string_lossy().into_owned()),
            image_exists: None,
            service_type: "Kernel Driver".into(),
            started: Some(false),
            start_name: String::new(),
            error_control: "Normal".into(),
            description: String::new(),
            sha256: None,
            signature_status: None,
            signer_subject: None,
            signer_thumbprint: None,
        };
        let mut inventory = DriverInventory::new(
            "2026-01-01T00:00:00Z".into(),
            HostInfo {
                computer_name: "TEST".into(),
                os_caption: "Test OS".into(),
                os_version: "1".into(),
                os_build: "1".into(),
                architecture: "64-bit".into(),
            },
            vec![record],
        );

        enrich_inventory(&mut inventory, false).unwrap();
        assert_eq!(inventory.drivers[0].image_exists, Some(false));
        assert!(inventory.drivers[0].sha256.is_none());
    }
}
