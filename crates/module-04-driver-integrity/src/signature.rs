use crate::models::{SignatureEnvelope, SignatureRecord};
use serde::Serialize;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::io::Write;
use std::process::{Command, Stdio};

const POWERSHELL_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$utf8 = [System.Text.UTF8Encoding]::new($false)
[Console]::InputEncoding = $utf8
[Console]::OutputEncoding = $utf8
$OutputEncoding = $utf8
$inputObject = [Console]::In.ReadToEnd() | ConvertFrom-Json
$paths = $inputObject.paths
$signatures = @(
    foreach ($path in @($paths)) {
        try {
            $signature = Get-AuthenticodeSignature -LiteralPath ([string]$path) -ErrorAction Stop
            [PSCustomObject]@{
                path = [string]$path
                status = [string]$signature.Status
                subject = if ($null -ne $signature.SignerCertificate) {
                    [string]$signature.SignerCertificate.Subject
                } else { $null }
                thumbprint = if ($null -ne $signature.SignerCertificate) {
                    [string]$signature.SignerCertificate.Thumbprint
                } else { $null }
                error = $null
            }
        } catch {
            [PSCustomObject]@{
                path = [string]$path
                status = 'Error'
                subject = $null
                thumbprint = $null
                error = [string]$_.Exception.Message
            }
        }
    }
)
$payload = [PSCustomObject]@{ signatures = @($signatures) }
$json = ConvertTo-Json -InputObject $payload -Depth 5 -Compress
[Console]::Out.WriteLine($json)
"#;

#[derive(Debug)]
pub enum SignatureError {
    UnsupportedPlatform,
    Serialize(serde_json::Error),
    ProcessStart(std::io::Error),
    WriteInput(std::io::Error),
    ProcessFailed { code: Option<i32>, stderr: String },
    InvalidJson(serde_json::Error),
    MissingResult(String),
}

impl fmt::Display for SignatureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => {
                write!(f, "Authenticode verification is available only on Windows")
            }
            Self::Serialize(error) => {
                write!(f, "Could not serialize signature input: {error}")
            }
            Self::ProcessStart(error) => {
                write!(f, "Could not start PowerShell: {error}")
            }
            Self::WriteInput(error) => {
                write!(f, "Could not send paths to PowerShell: {error}")
            }
            Self::ProcessFailed { code, stderr } => {
                write!(f, "PowerShell failed with exit code {code:?}: {stderr}")
            }
            Self::InvalidJson(error) => {
                write!(f, "PowerShell returned invalid signature JSON: {error}")
            }
            Self::MissingResult(path) => {
                write!(f, "PowerShell returned no signature result for {path}")
            }
        }
    }
}

impl Error for SignatureError {}

#[derive(Serialize)]
struct SignatureInput<'a> {
    paths: &'a [String],
}

#[cfg(windows)]
pub fn verify_signatures(
    paths: &[String],
) -> Result<BTreeMap<String, SignatureRecord>, SignatureError> {
    if paths.is_empty() {
        return Ok(BTreeMap::new());
    }

    let input = serde_json::to_vec(&SignatureInput { paths }).map_err(SignatureError::Serialize)?;

    let mut child = Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            POWERSHELL_SCRIPT,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(SignatureError::ProcessStart)?;

    let mut stdin = child.stdin.take().expect("piped stdin was requested");
    stdin
        .write_all(&input)
        .map_err(SignatureError::WriteInput)?;
    drop(stdin);

    let output = child
        .wait_with_output()
        .map_err(SignatureError::ProcessStart)?;

    if !output.status.success() {
        return Err(SignatureError::ProcessFailed {
            code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    let envelope: SignatureEnvelope =
        serde_json::from_slice(&output.stdout).map_err(SignatureError::InvalidJson)?;

    let signatures: BTreeMap<String, SignatureRecord> = envelope
        .signatures
        .into_iter()
        .map(|record| (record.path.to_ascii_lowercase(), record))
        .collect();

    for path in paths {
        if !signatures.contains_key(&path.to_ascii_lowercase()) {
            return Err(SignatureError::MissingResult(path.clone()));
        }
    }

    Ok(signatures)
}

#[cfg(not(windows))]
pub fn verify_signatures(
    _paths: &[String],
) -> Result<BTreeMap<String, SignatureRecord>, SignatureError> {
    Err(SignatureError::UnsupportedPlatform)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_error_is_descriptive_on_unsupported_platform() {
        let error = SignatureError::UnsupportedPlatform;
        assert!(error.to_string().contains("Windows"));
    }
}
