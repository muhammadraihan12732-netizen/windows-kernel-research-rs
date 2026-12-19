use crate::models::{DriverInventory, ForensicEvidence};
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

const MAX_EVIDENCE_FILE_SIZE: u64 = 256 * 1024 * 1024;
const MAX_PROCESS_RECORDS: usize = 1_000_000;
const MAX_MODULE_RECORDS: usize = 100_000;
const MAX_DRIVER_RECORDS: usize = 100_000;
const MAX_NETWORK_RECORDS: usize = 1_000_000;

pub fn load_evidence<P: AsRef<Path>>(path: P) -> Result<ForensicEvidence> {
    load_evidence_with_hash(path).map(|(evidence, _)| evidence)
}

pub fn load_evidence_with_hash<P: AsRef<Path>>(path: P) -> Result<(ForensicEvidence, String)> {
    let path = path.as_ref();
    let metadata = fs::metadata(path)
        .with_context(|| format!("Gagal membaca metadata evidence: {}", path.display()))?;
    if metadata.len() > MAX_EVIDENCE_FILE_SIZE {
        anyhow::bail!(
            "Evidence JSON {} melebihi batas ukuran {} byte",
            path.display(),
            MAX_EVIDENCE_FILE_SIZE
        );
    }

    let content = read_text_limited(path, MAX_EVIDENCE_FILE_SIZE)
        .with_context(|| format!("Gagal membaca evidence: {}", path.display()))?;
    let sha256 = sha256_text(&content);
    let evidence: ForensicEvidence =
        serde_json::from_str(&content).context("Format evidence JSON tidak valid")?;

    validate_evidence(&evidence)?;
    Ok((evidence, sha256))
}

pub fn load_driver_inventory<P: AsRef<Path>>(path: P) -> Result<DriverInventory> {
    load_driver_inventory_with_hash(path).map(|(inventory, _)| inventory)
}

pub fn load_driver_inventory_with_hash<P: AsRef<Path>>(
    path: P,
) -> Result<(DriverInventory, String)> {
    let path = path.as_ref();
    let metadata = fs::metadata(path)
        .with_context(|| format!("Gagal membaca metadata inventory: {}", path.display()))?;
    if metadata.len() > MAX_EVIDENCE_FILE_SIZE {
        anyhow::bail!(
            "Driver inventory {} melebihi batas ukuran {} byte",
            path.display(),
            MAX_EVIDENCE_FILE_SIZE
        );
    }

    let content = read_text_limited(path, MAX_EVIDENCE_FILE_SIZE)
        .with_context(|| format!("Gagal membaca driver inventory: {}", path.display()))?;
    let inventory: DriverInventory =
        serde_json::from_str(&content).context("Format driver inventory tidak valid")?;

    if inventory.drivers.len() > MAX_DRIVER_RECORDS {
        anyhow::bail!("Jumlah driver inventory melebihi batas analisis");
    }
    if inventory
        .drivers
        .iter()
        .any(|driver| driver.name.trim().is_empty())
    {
        anyhow::bail!("Driver inventory berisi entri tanpa nama");
    }

    Ok((inventory, sha256_text(&content)))
}

fn read_text_limited(path: &Path, maximum_bytes: u64) -> Result<String> {
    let file = File::open(path)?;
    let mut content = String::new();
    file.take(maximum_bytes.saturating_add(1))
        .read_to_string(&mut content)?;

    if content.len() as u64 > maximum_bytes {
        anyhow::bail!("File melebihi batas ukuran {maximum_bytes} byte");
    }

    Ok(content)
}

fn sha256_text(content: &str) -> String {
    format!("{:x}", Sha256::digest(content.as_bytes()))
}

fn validate_evidence(evidence: &ForensicEvidence) -> Result<()> {
    if evidence.metadata.case_id.trim().is_empty() {
        anyhow::bail!("case_id tidak boleh kosong");
    }
    if evidence.processes.len() > MAX_PROCESS_RECORDS
        || evidence.scanned_processes.len() > MAX_PROCESS_RECORDS
    {
        anyhow::bail!("Jumlah process record melebihi batas analisis");
    }
    if evidence.kernel_modules.len() > MAX_MODULE_RECORDS {
        anyhow::bail!("Jumlah kernel module melebihi batas analisis");
    }
    if evidence.drivers.len() > MAX_DRIVER_RECORDS {
        anyhow::bail!("Jumlah driver record melebihi batas analisis");
    }
    if evidence.network_connections.len() > MAX_NETWORK_RECORDS {
        anyhow::bail!("Jumlah network record melebihi batas analisis");
    }
    if evidence
        .processes
        .iter()
        .any(|process| process.name.trim().is_empty())
        || evidence
            .scanned_processes
            .iter()
            .any(|process| process.name.trim().is_empty())
    {
        anyhow::bail!("Ditemukan process record tanpa nama");
    }
    if evidence
        .kernel_modules
        .iter()
        .any(|module| module.name.trim().is_empty())
        || evidence
            .drivers
            .iter()
            .any(|driver| driver.name.trim().is_empty())
    {
        anyhow::bail!("Ditemukan module atau driver record tanpa nama");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_reader_rejects_growth_past_limit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bounded.json");
        fs::write(&path, "123456789").unwrap();

        assert!(read_text_limited(&path, 8).is_err());
        assert_eq!(read_text_limited(&path, 9).unwrap(), "123456789");
    }
}
