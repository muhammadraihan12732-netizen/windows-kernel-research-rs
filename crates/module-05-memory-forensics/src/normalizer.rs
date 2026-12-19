use crate::models::ForensicEvidence;

pub fn normalize_evidence(evidence: &mut ForensicEvidence) {
    for process in evidence
        .processes
        .iter_mut()
        .chain(evidence.scanned_processes.iter_mut())
    {
        process.name = normalize_name(&process.name);
        if let Some(path) = process.image_path.as_mut() {
            *path = normalize_path(path);
        }
    }

    for module in &mut evidence.kernel_modules {
        module.name = normalize_name(&module.name);
        if let Some(path) = module.path.as_mut() {
            *path = normalize_path(path);
        }
    }

    for driver in &mut evidence.drivers {
        driver.name = normalize_name(&driver.name);
        if let Some(path) = driver.path.as_mut() {
            *path = normalize_path(path);
        }
        if let Some(hash) = driver.sha256.as_mut() {
            *hash = hash.trim().to_ascii_lowercase();
        }
        if let Some(status) = driver.signature_status.as_mut() {
            *status = status.trim().to_ascii_lowercase();
        }
    }
}

pub fn normalize_name(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

pub fn normalize_path(value: &str) -> String {
    value.trim().replace('/', "\\").to_ascii_lowercase()
}

pub fn is_user_writable_location(path: &str) -> bool {
    let path = normalize_path(path);
    [
        "\\users\\",
        "\\appdata\\",
        "\\temp\\",
        "\\downloads\\",
        "\\desktop\\",
    ]
    .iter()
    .any(|indicator| path.contains(indicator))
}
