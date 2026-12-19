//! Adapter for `ioctl-core`.

use chrono::Utc;
use ioctl_core::{analyze_ioctl, IoctlCode};
use kernellab_contracts::{FindingRecord, FindingSource, FindingStatus, Severity};
use uuid::Uuid;

/// Decoded CTL_CODE fields with a stable, serializable shape.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IoctlDecode {
    pub raw: u32,
    pub raw_hex: String,
    pub device_type: u16,
    pub function: u16,
    pub access: String,
    pub method: String,
}

pub fn decode(raw: u32) -> IoctlDecode {
    let code = IoctlCode::decode(raw);
    IoctlDecode {
        raw,
        raw_hex: code.to_hex(),
        device_type: code.device_type(),
        function: code.function(),
        access: code.access().as_str().to_string(),
        method: code.method().as_str().to_string(),
    }
}

/// Static design findings for a raw CTL_CODE.
pub fn findings(raw: u32) -> Vec<FindingRecord> {
    let code = IoctlCode::decode(raw);
    analyze_ioctl(&code)
        .into_iter()
        .map(|finding| FindingRecord {
            id: Uuid::new_v4(),
            job_id: None,
            rule_id: finding.rule_id.to_string(),
            title: finding.title.to_string(),
            severity: map_severity(finding.severity),
            confidence: 50,
            description: finding.description.to_string(),
            evidence: vec![format!("raw={}", code.to_hex())],
            recommendation: finding.recommendation.to_string(),
            related_pid: None,
            related_driver: None,
            source: FindingSource::Ioctl,
            status: FindingStatus::Open,
            created_at: Utc::now(),
        })
        .collect()
}

fn map_severity(severity: ioctl_core::Severity) -> Severity {
    match severity {
        ioctl_core::Severity::Info => Severity::Info,
        ioctl_core::Severity::Warning => Severity::Medium,
        ioctl_core::Severity::High => Severity::High,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_method_neither() {
        // DeviceType 0x8000, Access FILE_ANY_ACCESS, Function 0x800, METHOD_NEITHER.
        let decoded = decode(0x8000_2003);

        assert_eq!(decoded.device_type, 0x8000);
        assert_eq!(decoded.function, 0x800);
        assert_eq!(decoded.method, "METHOD_NEITHER");
    }

    #[test]
    fn neither_method_produces_a_high_finding() {
        let findings = findings(0x8000_2003);

        assert!(findings
            .iter()
            .any(|finding| finding.severity == Severity::High));
    }
}
