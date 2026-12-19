use ioctl_core::{analyze_ioctl, IoctlCode};
use module_05_memory_forensics::models::ForensicEvidence;
use serde::Serialize;
use std::fmt;

const SAMPLE_EVIDENCE: &str =
    include_str!("../../module-05-memory-forensics/data/sample_evidence.json");
const JSON: &str = "application/json; charset=utf-8";

#[derive(Clone)]
pub struct AppState {
    evidence: ForensicEvidence,
}

impl AppState {
    pub fn load() -> Result<Self, serde_json::Error> {
        let evidence = serde_json::from_str(SAMPLE_EVIDENCE)?;
        Ok(Self { evidence })
    }

    pub fn evidence_snapshot(&self) -> &ForensicEvidence {
        &self.evidence
    }
}

pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

#[derive(Serialize)]
pub struct ErrorBody {
    pub error: &'static str,
    pub code: &'static str,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub version: &'static str,
    pub data_source: &'static str,
    pub read_only: bool,
}

#[derive(Serialize)]
pub struct OverviewResponse {
    pub host: &'static str,
    pub os: String,
    pub driver_count: usize,
    pub missing_driver_images: usize,
    pub process_count: usize,
    pub kernel_module_count: usize,
    pub scanned_process_count: usize,
    pub network_connection_count: usize,
    pub evidence_case: String,
    pub data_source: &'static str,
}

#[derive(Serialize)]
pub struct ModuleInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub status: &'static str,
    pub description: &'static str,
}

#[derive(Serialize)]
pub struct DecodeFinding {
    pub severity: &'static str,
    pub rule_id: &'static str,
    pub title: &'static str,
    pub recommendation: &'static str,
}

#[derive(Serialize)]
pub struct DecodeResponse {
    pub raw: String,
    pub device_type: String,
    pub function: String,
    pub access: &'static str,
    pub method: &'static str,
    pub findings: Vec<DecodeFinding>,
    pub disclaimer: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeInputError {
    InvalidCode,
}

impl fmt::Display for DecodeInputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCode => {
                formatter.write_str("Provide a decimal or 32-bit hexadecimal IOCTL code.")
            }
        }
    }
}

impl std::error::Error for DecodeInputError {}

pub fn get_dashboard_overview(state: &AppState) -> OverviewResponse {
    overview(&state.evidence)
}

pub fn list_modules() -> Vec<ModuleInfo> {
    modules()
}

pub fn route(method: &str, target: &str, state: &AppState) -> Response {
    if method != "GET" {
        return error(
            405,
            "method_not_allowed",
            "Only GET requests are supported.",
        );
    }

    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if path == "/api/health" {
        return json(
            200,
            &HealthResponse {
                status: "online",
                version: env!("CARGO_PKG_VERSION"),
                data_source: "synthetic",
                read_only: true,
            },
        );
    }
    if path == "/api/overview" {
        return json(200, &get_dashboard_overview(state));
    }
    if path == "/api/modules" {
        return json(200, &list_modules());
    }
    if path == "/api/evidence" {
        return json(200, &state.evidence);
    }
    if path == "/api/version" {
        return json(
            200,
            &HealthResponse {
                status: "online",
                version: env!("CARGO_PKG_VERSION"),
                data_source: "synthetic",
                read_only: true,
            },
        );
    }
    if path == "/api/ioctl/decode" {
        return decode(query);
    }
    if let Some(asset) = crate::assets::get(path) {
        return Response {
            status: 200,
            content_type: asset.content_type,
            body: asset.bytes.to_vec(),
        };
    }
    error(404, "not_found", "The requested route was not found.")
}

fn overview(evidence: &ForensicEvidence) -> OverviewResponse {
    OverviewResponse {
        host: "Synthetic evidence fixture",
        os: evidence.metadata.operating_system.clone(),
        driver_count: evidence.drivers.len(),
        missing_driver_images: evidence
            .drivers
            .iter()
            .filter(|driver| driver.path.is_none())
            .count(),
        process_count: evidence.processes.len(),
        kernel_module_count: evidence.kernel_modules.len(),
        scanned_process_count: evidence.scanned_processes.len(),
        network_connection_count: evidence.network_connections.len(),
        evidence_case: evidence.metadata.case_id.clone(),
        data_source: "synthetic",
    }
}

fn modules() -> Vec<ModuleInfo> {
    vec![
        ModuleInfo {
            id: "01",
            name: "IOCTL Core",
            kind: "Static code decoder",
            status: "ready",
            description: "Decodes CTL_CODE fields and applies basic design heuristics without sending device requests.",
        },
        ModuleInfo {
            id: "02",
            name: "IOCTL Analyzer",
            kind: "Command-line analyzer",
            status: "review",
            description: "Offline CLI analysis; its commands are not executed by the dashboard.",
        },
        ModuleInfo {
            id: "03",
            name: "WDM Model",
            kind: "User-mode simulator",
            status: "review",
            description: "Models selected request and buffer contracts; it is not a kernel driver.",
        },
        ModuleInfo {
            id: "04",
            name: "Driver Analyzer",
            kind: "Inventory and metadata",
            status: "planned",
            description: "Not exposed by this dashboard backend; no live driver inventory is collected here.",
        },
        ModuleInfo {
            id: "04I",
            name: "Driver Integrity",
            kind: "Hash and signature metadata",
            status: "planned",
            description: "Not exposed by this dashboard backend; no files are read or hashed automatically.",
        },
        ModuleInfo {
            id: "05",
            name: "Memory Forensics",
            kind: "Offline evidence snapshot",
            status: "ready",
            description: "Serves the bundled synthetic evidence fixture; it does not acquire memory.",
        },
    ]
}

fn decode(query: &str) -> Response {
    let code = match query_value(query, "code") {
        Ok(Some(value)) => value,
        Ok(None) => return error(400, "missing_code", "The code query parameter is required."),
        Err(()) => return error(400, "invalid_query", "The query string is invalid."),
    };
    match decode_ioctl_code(&code) {
        Ok(decoded) => json(200, &decoded),
        Err(DecodeInputError::InvalidCode) => {
            return error(
                400,
                "invalid_code",
                "Provide a decimal or 32-bit hexadecimal IOCTL code.",
            )
        }
    }
}

pub fn decode_ioctl_code(input: &str) -> Result<DecodeResponse, DecodeInputError> {
    let raw = parse_ioctl_code(input).map_err(|()| DecodeInputError::InvalidCode)?;
    let decoded = IoctlCode::decode(raw);
    let findings = analyze_ioctl(&decoded)
        .into_iter()
        .map(|finding| DecodeFinding {
            severity: finding.severity.as_str(),
            rule_id: finding.rule_id,
            title: finding.title,
            recommendation: finding.recommendation,
        })
        .collect();

    Ok(DecodeResponse {
        raw: format!("0x{raw:08X}"),
        device_type: format!("0x{:04X}", decoded.device_type()),
        function: format!("0x{:03X}", decoded.function()),
        access: decoded.access().as_str(),
        method: decoded.method().as_str(),
        findings,
        disclaimer: "Static field decoding only. Findings are review indicators, not proof of vulnerability; no IOCTL is sent to a device.",
    })
}

fn parse_ioctl_code(input: &str) -> Result<u32, ()> {
    let value = input.trim();
    if value.is_empty() || value.len() > 10 {
        return Err(());
    }
    if let Some(hex) = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        if hex.is_empty() || hex.len() > 8 {
            return Err(());
        }
        u32::from_str_radix(hex, 16).map_err(|_| ())
    } else {
        value.parse::<u32>().map_err(|_| ())
    }
}

fn query_value(query: &str, wanted: &str) -> Result<Option<String>, ()> {
    let mut result = None;
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = decode_component(key)?;
        if key == wanted {
            if result.is_some() {
                return Err(());
            }
            result = Some(decode_component(value)?);
        }
    }
    Ok(result)
}

fn decode_component(value: &str) -> Result<String, ()> {
    let source = value.as_bytes();
    let mut decoded = Vec::with_capacity(source.len());
    let mut index = 0;
    while index < source.len() {
        match source[index] {
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            b'%' => {
                if index + 2 >= source.len() {
                    return Err(());
                }
                let high = hex_nibble(source[index + 1]).ok_or(())?;
                let low = hex_nibble(source[index + 2]).ok_or(())?;
                decoded.push((high << 4) | low);
                index += 3;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).map_err(|_| ())
}

fn hex_nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

fn json<T: Serialize>(status: u16, value: &T) -> Response {
    match serde_json::to_vec(value) {
        Ok(body) => Response {
            status,
            content_type: JSON,
            body,
        },
        Err(serialization_error) => {
            eprintln!("response serialization failed: {serialization_error}");
            error(
                500,
                "internal_error",
                "The response could not be serialized.",
            )
        }
    }
}

fn error(status: u16, code: &'static str, message: &'static str) -> Response {
    json(
        status,
        &ErrorBody {
            error: message,
            code,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> AppState {
        AppState::load().expect("bundled fixture should be valid JSON")
    }

    fn body_json(response: Response) -> serde_json::Value {
        serde_json::from_slice(&response.body).expect("response should be JSON")
    }

    #[test]
    fn decodes_hexadecimal_and_decimal_ioctl_values() {
        for target in [
            "/api/ioctl/decode?code=0x222004",
            "/api/ioctl/decode?code=2236420",
        ] {
            let response = route("GET", target, &state());
            assert_eq!(response.status, 200);
            assert_eq!(body_json(response)["method"], "METHOD_BUFFERED");
        }
    }

    #[test]
    fn rejects_malformed_and_overflowing_ioctl_values() {
        for target in [
            "/api/ioctl/decode?code=0xGG",
            "/api/ioctl/decode?code=4294967296",
            "/api/ioctl/decode?code=0x",
        ] {
            assert_eq!(route("GET", target, &state()).status, 400);
        }
    }

    #[test]
    fn rejects_duplicate_ioctl_parameters() {
        let response = route("GET", "/api/ioctl/decode?code=1&code=2", &state());
        assert_eq!(response.status, 400);
        assert_eq!(body_json(response)["code"], "invalid_query");
    }

    #[test]
    fn serves_synthetic_overview_and_evidence() {
        let overview = body_json(route("GET", "/api/overview", &state()));
        assert_eq!(overview["data_source"], "synthetic");
        assert_eq!(overview["evidence_case"], "LAB-WIN-005");
        assert_eq!(overview["process_count"], 3);

        let evidence = body_json(route("GET", "/api/evidence", &state()));
        assert_eq!(evidence["metadata"]["notes"], "Synthetic training evidence");
    }

    #[test]
    fn enforces_get_and_known_routes() {
        assert_eq!(route("POST", "/api/health", &state()).status, 405);
        assert_eq!(route("GET", "/..%2fCargo.toml", &state()).status, 404);
        assert_eq!(route("GET", "/api/missing", &state()).status, 404);
    }
}
