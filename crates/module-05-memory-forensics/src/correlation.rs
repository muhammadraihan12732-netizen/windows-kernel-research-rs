use crate::models::{DriverInventory, ForensicEvidence, MemoryDriverRecord};
use crate::normalizer::{normalize_name, normalize_path};
use std::collections::HashSet;

pub fn find_unlinked_processes(evidence: &ForensicEvidence) -> Vec<u64> {
    let listed: HashSet<u64> = evidence
        .processes
        .iter()
        .map(|process| process.pid)
        .collect();
    let mut result: Vec<u64> = evidence
        .scanned_processes
        .iter()
        .filter(|process| !listed.contains(&process.pid))
        .map(|process| process.pid)
        .collect();

    result.sort_unstable();
    result.dedup();
    result
}

pub fn find_unmatched_drivers(
    evidence: &ForensicEvidence,
    inventory: &DriverInventory,
) -> Vec<MemoryDriverRecord> {
    let inventory_names: HashSet<String> = inventory
        .drivers
        .iter()
        .map(|driver| normalize_name(&driver.name))
        .collect();

    evidence
        .drivers
        .iter()
        .filter(|driver| !inventory_names.contains(&normalize_name(&driver.name)))
        .cloned()
        .collect()
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn find_hash_mismatches(
    evidence: &ForensicEvidence,
    inventory: &DriverInventory,
) -> Vec<String> {
    let mut mismatches = Vec::new();

    for memory_driver in &evidence.drivers {
        let Some(memory_hash) = memory_driver.sha256.as_deref() else {
            continue;
        };
        let Some(memory_path) = memory_driver.path.as_deref() else {
            continue;
        };
        if !is_sha256(memory_hash) {
            continue;
        }

        let matching = inventory.drivers.iter().find(|item| {
            normalize_name(&item.name) == normalize_name(&memory_driver.name)
                && item
                    .path
                    .as_deref()
                    .map(|path| normalize_path(path) == normalize_path(memory_path))
                    .unwrap_or(false)
        });

        if let Some(item) = matching {
            if let Some(inventory_hash) = item.sha256.as_deref() {
                if is_sha256(inventory_hash) && !memory_hash.eq_ignore_ascii_case(inventory_hash) {
                    mismatches.push(memory_driver.name.clone());
                }
            }
        }
    }

    mismatches.sort_unstable();
    mismatches.dedup();
    mismatches
}
