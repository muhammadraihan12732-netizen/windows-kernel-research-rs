//! Read-only Windows driver inventory collector.
//!
//! The collector queries the CIM classes `Win32_SystemDriver`,
//! `Win32_OperatingSystem`, and `Win32_ComputerSystem` through a fixed
//! PowerShell script, parses the JSON payload in Rust, and builds a
//! [`DriverInventory`].
//!
//! Safety guarantees:
//!
//! - No driver is loaded, unloaded, installed, started, stopped, or
//!   reconfigured.
//! - No kernel memory is read or written.
//! - No device handle is opened and no IOCTL is sent.
//! - The PowerShell script is a compile-time constant; no external input
//!   is interpolated into it.
//! - The only filesystem operation is a read-only `metadata` check used to
//!   report whether a driver image path currently resolves to a file.
//!
//! The public API is intentionally unchanged:
//!
//! ```ignore
//! let inventory = driver_analyzer::collect_windows()?;
//! ```
//!
//! Parsing is separated from process execution ([`parse_cim_output`]) so the
//! payload handling can be unit tested without invoking PowerShell.

use crate::models::{DriverInventory, DriverRecord, HostInfo};
use crate::path::{extract_image_path, normalize_windows_path};

use chrono::Utc;
use serde_json::Value;

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Fixed, read-only CIM query.
///
/// The script never accepts parameters and never writes to the system.
/// `ConvertTo-Json` receives an explicit `@()` array wrapper for drivers so
/// that a single driver still produces a JSON array.
const CIM_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$utf8 = [System.Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding = $utf8
$os = Get-CimInstance -ClassName Win32_OperatingSystem
$cs = Get-CimInstance -ClassName Win32_ComputerSystem
$drivers = @(Get-CimInstance -ClassName Win32_SystemDriver)
$payload = [PSCustomObject]@{
    computer_name     = [string]$cs.Name
    os_caption        = [string]$os.Caption
    os_version        = [string]$os.Version
    os_build          = [string]$os.BuildNumber
    architecture      = [string]$os.OSArchitecture
    windows_directory = [string]$os.WindowsDirectory
    collected_at_utc  = [DateTime]::UtcNow.ToString('o')
    drivers = @($drivers | ForEach-Object {
        [PSCustomObject]@{
            name          = [string]$_.Name
            display_name  = [string]$_.DisplayName
            state         = [string]$_.State
            start_mode    = [string]$_.StartMode
            path_name     = [string]$_.PathName
            service_type  = [string]$_.ServiceType
            started       = if ($null -eq $_.Started) { $null } else { [bool]$_.Started }
            start_name    = [string]$_.StartName
            error_control = [string]$_.ErrorControl
            description   = [string]$_.Description
        }
    })
}
[Console]::Out.Write((ConvertTo-Json -InputObject $payload -Depth 6 -Compress))
"#;

/// Errors produced by the driver inventory collector.
#[derive(Debug)]
pub enum CollectorError {
    /// The collector was invoked on a platform without Windows CIM.
    UnsupportedPlatform,

    /// PowerShell could not be started.
    ProcessStart(io::Error),

    /// PowerShell exited with a non-zero status.
    ProcessFailed { code: Option<i32>, stderr: String },

    /// PowerShell output was not valid JSON.
    InvalidJson(serde_json::Error),

    /// JSON was valid but did not match the expected CIM payload shape.
    InvalidPayload(String),
}

impl fmt::Display for CollectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => write!(
                f,
                "Driver inventory collection requires Windows CIM (Win32_SystemDriver)"
            ),
            Self::ProcessStart(error) => {
                write!(f, "Could not start PowerShell for CIM collection: {error}")
            }
            Self::ProcessFailed { code, stderr } => {
                write!(
                    f,
                    "PowerShell CIM collection failed (exit {code:?}): {stderr}"
                )
            }
            Self::InvalidJson(error) => {
                write!(f, "PowerShell returned invalid CIM JSON: {error}")
            }
            Self::InvalidPayload(message) => {
                write!(f, "PowerShell returned an invalid CIM payload: {message}")
            }
        }
    }
}

impl Error for CollectorError {}

impl From<serde_json::Error> for CollectorError {
    fn from(value: serde_json::Error) -> Self {
        Self::InvalidJson(value)
    }
}

impl From<io::Error> for CollectorError {
    fn from(value: io::Error) -> Self {
        Self::ProcessStart(value)
    }
}

/// Collects the current Windows driver inventory through read-only CIM.
///
/// On non-Windows platforms this returns [`CollectorError::UnsupportedPlatform`]
/// so the crate still compiles and tests can run elsewhere.
#[cfg(windows)]
pub fn collect_windows() -> Result<DriverInventory, CollectorError> {
    let output = Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            CIM_SCRIPT,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(CollectorError::ProcessStart)?;

    if !output.status.success() {
        return Err(CollectorError::ProcessFailed {
            code: output.status.code(),
            stderr: bounded_text(&output.stderr),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_cim_output(&stdout)
}

/// Non-Windows stub that preserves the public API shape.
#[cfg(not(windows))]
pub fn collect_windows() -> Result<DriverInventory, CollectorError> {
    Err(CollectorError::UnsupportedPlatform)
}

/// Parses the JSON payload produced by the CIM script.
///
/// The parser accepts both shapes that PowerShell can emit:
///
/// - `"drivers": [ ... ]` (preferred, produced by the `@()` wrapper)
/// - `"drivers": { ... }` (a single object)
/// - `"drivers": null` or a missing key (treated as an empty inventory)
///
/// Drivers without a usable name are skipped and host identity fields fall
/// back to `"unknown"`. A payload that provides neither a computer name nor an
/// OS caption is rejected as invalid.
pub fn parse_cim_output(json: &str) -> Result<DriverInventory, CollectorError> {
    let trimmed = json.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Err(CollectorError::InvalidPayload(
            "collector returned no JSON output".to_string(),
        ));
    }

    let value: Value = serde_json::from_str(trimmed)?;
    build_inventory(&value)
}

fn build_inventory(value: &Value) -> Result<DriverInventory, CollectorError> {
    if !value.is_object() {
        return Err(CollectorError::InvalidPayload(
            "top-level JSON value must be an object".to_string(),
        ));
    }

    let host = HostInfo {
        computer_name: string_field(value, "computer_name", "unknown"),
        os_caption: string_field(value, "os_caption", "unknown"),
        os_version: string_field(value, "os_version", "unknown"),
        os_build: string_field(value, "os_build", "unknown"),
        architecture: string_field(value, "architecture", "unknown"),
    };

    if host.computer_name == "unknown" && host.os_caption == "unknown" {
        return Err(CollectorError::InvalidPayload(
            "host identity fields are missing (computer_name and os_caption)".to_string(),
        ));
    }

    let system_root =
        optional_string_field(value, "windows_directory").filter(|root| !root.trim().is_empty());

    let mut drivers = Vec::new();
    for entry in driver_entries(value)? {
        if let Some(record) = parse_driver(&entry, system_root.as_deref()) {
            drivers.push(record);
        }
    }

    // Deterministic ordering keeps reports reproducible across runs.
    drivers.sort_by(|left, right| {
        left.name
            .to_ascii_lowercase()
            .cmp(&right.name.to_ascii_lowercase())
            .then_with(|| left.path_name.cmp(&right.path_name))
    });

    let collected_at_utc = optional_string_field(value, "collected_at_utc")
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| Utc::now().to_rfc3339());

    Ok(DriverInventory::new(collected_at_utc, host, drivers))
}

fn driver_entries(value: &Value) -> Result<Vec<Value>, CollectorError> {
    match value.get("drivers") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => Ok(items.clone()),
        Some(Value::Object(_)) => Ok(vec![value.get("drivers").expect("checked above").clone()]),
        Some(_) => Err(CollectorError::InvalidPayload(
            "drivers must be an array, an object, or null".to_string(),
        )),
    }
}

fn parse_driver(value: &Value, system_root: Option<&str>) -> Option<DriverRecord> {
    if !value.is_object() {
        return None;
    }

    let name = optional_string_field(value, "name")?.trim().to_string();
    if name.is_empty() {
        return None;
    }

    let path_name = optional_string_field(value, "path_name").unwrap_or_default();
    let (image_path, image_exists) = resolve_image_path(&path_name, system_root);

    Some(DriverRecord {
        name,
        display_name: optional_string_field(value, "display_name").unwrap_or_default(),
        state: optional_string_field(value, "state").unwrap_or_default(),
        start_mode: optional_string_field(value, "start_mode").unwrap_or_default(),
        path_name,
        image_path,
        image_exists,
        service_type: optional_string_field(value, "service_type").unwrap_or_default(),
        started: value.get("started").and_then(Value::as_bool),
        start_name: optional_string_field(value, "start_name").unwrap_or_default(),
        error_control: optional_string_field(value, "error_control").unwrap_or_default(),
        description: optional_string_field(value, "description").unwrap_or_default(),
        sha256: None,
        signature_status: None,
        signer_subject: None,
        signer_thumbprint: None,
    })
}

fn resolve_image_path(
    path_name: &str,
    system_root: Option<&str>,
) -> (Option<String>, Option<bool>) {
    let Some(extracted) = extract_image_path(path_name) else {
        return (None, None);
    };
    let Some(normalized) = normalize_windows_path(&extracted, system_root) else {
        return (None, None);
    };
    let status = file_status(&normalized);
    (Some(normalized), status)
}

/// Read-only existence check.
///
/// Only `NotFound` is reported as a definitive "missing" file. Permission
/// errors and other failures remain `None` ("unknown") so the detection layer
/// does not claim a file is absent when it could not be inspected.
fn file_status(path: &str) -> Option<bool> {
    match fs::metadata(Path::new(path)) {
        Ok(metadata) => Some(metadata.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Some(false),
        Err(_) => None,
    }
}

fn string_field(value: &Value, key: &str, fallback: &str) -> String {
    optional_string_field(value, key)
        .filter(|item| !item.trim().is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn optional_string_field(value: &Value, key: &str) -> Option<String> {
    match value.get(key)? {
        Value::String(text) => Some(text.clone()),
        Value::Null => None,
        other => Some(other.to_string()),
    }
}

fn bounded_text(bytes: &[u8]) -> String {
    const MAX_CHARS: usize = 1024;

    let text = String::from_utf8_lossy(bytes);
    let trimmed = text.trim();
    if trimmed.chars().count() <= MAX_CHARS {
        trimmed.to_string()
    } else {
        let truncated: String = trimmed.chars().take(MAX_CHARS).collect();
        format!("{truncated}...")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(drivers: &str) -> String {
        format!(
            r#"{{
                "computer_name": "LAB-PC",
                "os_caption": "Microsoft Windows 11 Pro",
                "os_version": "10.0.26100",
                "os_build": "26100",
                "architecture": "64-bit",
                "windows_directory": "C:\\Windows",
                "collected_at_utc": "2026-12-15T00:00:00Z",
                "drivers": {drivers}
            }}"#
        )
    }

    #[test]
    fn parses_multiple_drivers_in_deterministic_order() {
        let json = payload(
            r#"[
                {
                    "name": "zeta",
                    "display_name": "Zeta Driver",
                    "state": "Stopped",
                    "start_mode": "Manual",
                    "path_name": "C:\\Windows\\System32\\drivers\\zeta.sys",
                    "service_type": "Kernel Driver",
                    "started": false,
                    "start_name": "",
                    "error_control": "Normal",
                    "description": "synthetic"
                },
                {
                    "name": "Alpha",
                    "display_name": "Alpha Driver",
                    "state": "Running",
                    "start_mode": "Boot",
                    "path_name": "\\SystemRoot\\System32\\drivers\\alpha.sys",
                    "service_type": "Kernel Driver",
                    "started": true,
                    "start_name": "",
                    "error_control": "Critical",
                    "description": "synthetic"
                }
            ]"#,
        );

        let inventory = parse_cim_output(&json).unwrap();

        assert_eq!(inventory.schema_version, 1);
        assert_eq!(inventory.host.computer_name, "LAB-PC");
        assert_eq!(inventory.host.os_build, "26100");
        assert_eq!(inventory.driver_count(), 2);
        assert_eq!(inventory.drivers[0].name, "Alpha");
        assert_eq!(inventory.drivers[1].name, "zeta");
        assert_eq!(inventory.drivers[0].started, Some(true));
        assert_eq!(inventory.drivers[1].started, Some(false));
        assert_eq!(
            inventory.drivers[0].image_path.as_deref(),
            Some(r"C:\Windows\System32\drivers\alpha.sys")
        );
    }

    #[test]
    fn accepts_a_single_driver_object() {
        let json = payload(
            r#"{
                "name": "single",
                "path_name": "C:\\Windows\\System32\\drivers\\single.sys",
                "state": "Stopped",
                "start_mode": "Manual",
                "service_type": "Kernel Driver"
            }"#,
        );

        let inventory = parse_cim_output(&json).unwrap();

        assert_eq!(inventory.driver_count(), 1);
        assert_eq!(inventory.drivers[0].name, "single");
        assert_eq!(inventory.drivers[0].display_name, "");
    }

    #[test]
    fn treats_missing_or_null_drivers_as_empty_inventory() {
        for drivers in ["null", "[]"] {
            let inventory = parse_cim_output(&payload(drivers)).unwrap();
            assert_eq!(inventory.driver_count(), 0);
        }

        let json = r#"{
            "computer_name": "LAB-PC",
            "os_caption": "Windows"
        }"#;
        let inventory = parse_cim_output(json).unwrap();
        assert_eq!(inventory.driver_count(), 0);
        assert_eq!(inventory.host.architecture, "unknown");
    }

    #[test]
    fn skips_drivers_without_a_name() {
        let json = payload(
            r#"[
                { "name": "   ", "path_name": "C:\\temp\\blank.sys" },
                { "name": "valid", "path_name": "C:\\Windows\\System32\\drivers\\valid.sys" }
            ]"#,
        );

        let inventory = parse_cim_output(&json).unwrap();

        assert_eq!(inventory.driver_count(), 1);
        assert_eq!(inventory.drivers[0].name, "valid");
    }

    #[test]
    fn rejects_invalid_json() {
        let error = parse_cim_output("{not json").unwrap_err();
        assert!(matches!(error, CollectorError::InvalidJson(_)));
    }

    #[test]
    fn rejects_empty_output() {
        let error = parse_cim_output("   ").unwrap_err();
        assert!(matches!(error, CollectorError::InvalidPayload(_)));
    }

    #[test]
    fn rejects_missing_host_identity() {
        let error = parse_cim_output(r#"{"drivers": []}"#).unwrap_err();
        assert!(matches!(error, CollectorError::InvalidPayload(_)));
    }

    #[test]
    fn rejects_non_object_payload_and_bad_driver_shape() {
        assert!(parse_cim_output("[]").is_err());
        assert!(parse_cim_output(&payload("\"not-a-list\"")).is_err());
    }

    #[test]
    fn normalizes_system_root_and_marks_unknown_paths_missing() {
        let json = payload(
            r#"[{
                "name": "demo",
                "path_name": "\\SystemRoot\\System32\\drivers\\__kernellab_missing__.sys"
            }]"#,
        );

        let inventory = parse_cim_output(&json).unwrap();
        let driver = &inventory.drivers[0];

        assert_eq!(
            driver.image_path.as_deref(),
            Some(r"C:\Windows\System32\drivers\__kernellab_missing__.sys")
        );
        assert_eq!(driver.image_exists, Some(false));
    }
}
