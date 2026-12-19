use crate::correlation::{find_hash_mismatches, find_unlinked_processes, find_unmatched_drivers};
use crate::models::{DriverInventory, Finding, ForensicEvidence, Severity};
use crate::normalizer::{is_user_writable_location, normalize_name};
use std::collections::HashSet;

fn finding(
    rule_id: &str,
    title: &str,
    severity: Severity,
    confidence: u8,
    description: &str,
    evidence: Vec<String>,
    recommendation: &str,
    related_pid: Option<u64>,
    related_driver: Option<String>,
) -> Finding {
    Finding {
        rule_id: rule_id.to_string(),
        title: title.to_string(),
        severity,
        confidence,
        description: description.to_string(),
        evidence,
        recommendation: recommendation.to_string(),
        related_pid,
        related_driver,
    }
}

pub fn analyze(evidence: &ForensicEvidence, inventory: Option<&DriverInventory>) -> Vec<Finding> {
    let mut findings = Vec::new();

    for pid in find_unlinked_processes(evidence) {
        findings.push(finding(
            "MEM-001",
            "Process scan/list discrepancy",
            Severity::High,
            65,
            "PID ditemukan dalam hasil pemindaian, tetapi tidak ada dalam daftar proses utama.",
            vec![format!("PID: {pid}")],
            "Periksa sumber data, waktu akuisisi, status proses, dan artefak proses terkait.",
            Some(pid),
            None,
        ));
    }

    if let Some(inventory) = inventory {
        for driver in find_unmatched_drivers(evidence, inventory) {
            findings.push(finding(
                "MEM-002",
                "Unmatched memory driver",
                Severity::Medium,
                55,
                "Driver pada bukti memori tidak ditemukan berdasarkan nama pada inventaris.",
                vec![
                    format!("Driver: {}", driver.name),
                    format!("Path: {:?}", driver.path),
                    format!("Source: {}", driver.source),
                ],
                "Validasi nama, path, waktu pengambilan data, dan kelengkapan inventaris.",
                None,
                Some(driver.name),
            ));
        }

        for driver_name in find_hash_mismatches(evidence, inventory) {
            findings.push(finding(
                "MEM-003",
                "Driver hash mismatch",
                Severity::High,
                80,
                "Hash driver pada bukti memori berbeda dari hash inventaris untuk nama dan path yang sama.",
                vec![format!("Driver: {driver_name}")],
                "Pastikan kedua hash berasal dari representasi file dan metode ekstraksi yang sebanding.",
                None,
                Some(driver_name),
            ));
        }
    }

    for driver in &evidence.drivers {
        let status = driver
            .signature_status
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();

        if matches!(status.as_str(), "unsigned" | "not_signed" | "notsigned") {
            findings.push(finding(
                "MEM-004",
                "Unsigned driver indicator",
                Severity::Medium,
                60,
                "Data driver menunjukkan status tanda tangan tidak tersedia atau unsigned.",
                vec![
                    format!("Driver: {}", driver.name),
                    format!("Path: {:?}", driver.path),
                    format!("Status: {status}"),
                ],
                "Verifikasi file, sumber distribusi, metadata tanda tangan, dan kebijakan sistem.",
                None,
                Some(driver.name.clone()),
            ));
        }
    }

    for process in &evidence.processes {
        if let Some(path) = process.image_path.as_deref() {
            if is_user_writable_location(path) {
                findings.push(finding(
                    "MEM-005",
                    "Process executing from user-writable location",
                    Severity::Low,
                    40,
                    "Path proses berada di direktori pengguna atau temporary.",
                    vec![
                        format!("PID: {}", process.pid),
                        format!("Name: {}", process.name),
                        format!("Path: {path}"),
                    ],
                    "Periksa reputasi file, tanda tangan digital, hash, dan konteks eksekusinya.",
                    Some(process.pid),
                    None,
                ));
            }
        }
    }

    let known_pids: HashSet<u64> = evidence
        .processes
        .iter()
        .map(|process| process.pid)
        .collect();
    for process in &evidence.processes {
        if let Some(ppid) = process.ppid {
            if ppid != 0 && !known_pids.contains(&ppid) {
                findings.push(finding(
                    "MEM-006",
                    "Unresolved parent process",
                    Severity::Low,
                    35,
                    "Parent PID tidak ditemukan dalam daftar proses yang diimpor.",
                    vec![
                        format!("PID: {}", process.pid),
                        format!("PPID: {ppid}"),
                        format!("Name: {}", process.name),
                    ],
                    "Periksa kelengkapan hasil ekspor, proses yang sudah berakhir, dan waktu akuisisi.",
                    Some(process.pid),
                    None,
                ));
            }
        }
    }

    let mut module_names = HashSet::new();
    for module in &evidence.kernel_modules {
        let normalized = normalize_name(&module.name);
        if !module_names.insert(normalized) {
            findings.push(finding(
                "MEM-007",
                "Duplicate kernel module name",
                Severity::Low,
                30,
                "Nama modul kernel muncul lebih dari satu kali pada data yang diimpor.",
                vec![
                    format!("Module: {}", module.name),
                    format!("Base: {:?}", module.base_address),
                ],
                "Bandingkan alamat dasar, path, ukuran, dan sumber data sebelum menyimpulkan anomali.",
                None,
                Some(module.name.clone()),
            ));
        }
    }

    findings
}
