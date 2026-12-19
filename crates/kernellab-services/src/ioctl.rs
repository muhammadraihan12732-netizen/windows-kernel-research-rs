//! IOCTL workbench service.
//!
//! Decoding, encoding, and design review are purely offline operations. No
//! device handle is opened and no IOCTL is sent.

use ioctl_core::{Access, IoctlCode, TransferMethod};
use kernellab_contracts::{AppError, FindingRecord};

use crate::adapters::ioctl_core as adapter;

#[derive(Default)]
pub struct IoctlService;

impl IoctlService {
    pub fn decode(&self, raw: u32) -> adapter::IoctlDecode {
        adapter::decode(raw)
    }

    /// Decodes a hexadecimal string such as `0x0022A003`.
    pub fn decode_hex(&self, input: &str) -> Result<adapter::IoctlDecode, AppError> {
        let raw = parse_u32(input)?;
        Ok(self.decode(raw))
    }

    pub fn encode(
        &self,
        device_type: u32,
        function: u32,
        access: &str,
        method: &str,
    ) -> Result<adapter::IoctlDecode, AppError> {
        let access = parse_access(access)?;
        let method = parse_method(method)?;
        let code = IoctlCode::new(device_type, function, access, method)
            .map_err(|error| AppError::InvalidInput(error.to_string()))?;
        Ok(self.decode(code.encode()))
    }

    pub fn findings(&self, raw: u32) -> Vec<FindingRecord> {
        adapter::findings(raw)
    }
}

fn parse_u32(input: &str) -> Result<u32, AppError> {
    let trimmed = input.trim();
    let without_prefix = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    u32::from_str_radix(without_prefix, 16)
        .map_err(|_| AppError::InvalidInput(format!("invalid hexadecimal IOCTL code: {input}")))
}

fn parse_access(input: &str) -> Result<Access, AppError> {
    match input.trim().to_ascii_uppercase().as_str() {
        "FILE_ANY_ACCESS" | "ANY" | "0" => Ok(Access::Any),
        "FILE_READ_ACCESS" | "READ" | "1" => Ok(Access::Read),
        "FILE_WRITE_ACCESS" | "WRITE" | "2" => Ok(Access::Write),
        "FILE_READ_WRITE" | "READ_WRITE" | "READWRITE" | "3" => Ok(Access::ReadWrite),
        other => Err(AppError::InvalidInput(format!(
            "unsupported access value: {other}"
        ))),
    }
}

fn parse_method(input: &str) -> Result<TransferMethod, AppError> {
    match input.trim().to_ascii_uppercase().as_str() {
        "METHOD_BUFFERED" | "BUFFERED" | "0" => Ok(TransferMethod::Buffered),
        "METHOD_IN_DIRECT" | "IN_DIRECT" | "INDIRECT" | "1" => Ok(TransferMethod::InDirect),
        "METHOD_OUT_DIRECT" | "OUT_DIRECT" | "OUTDIRECT" | "2" => Ok(TransferMethod::OutDirect),
        "METHOD_NEITHER" | "NEITHER" | "3" => Ok(TransferMethod::Neither),
        other => Err(AppError::InvalidInput(format!(
            "unsupported transfer method: {other}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_hex_and_round_trips_encoding() {
        let service = IoctlService;
        let decoded = service.decode_hex("0x80002003").unwrap();

        assert_eq!(decoded.device_type, 0x8000);
        assert_eq!(decoded.function, 0x800);
        assert_eq!(decoded.method, "METHOD_NEITHER");

        let encoded = service
            .encode(0x8000, 0x800, "FILE_ANY_ACCESS", "METHOD_NEITHER")
            .unwrap();
        assert_eq!(encoded.raw, 0x8000_2003);
    }

    #[test]
    fn rejects_invalid_input() {
        let service = IoctlService;
        assert!(service.decode_hex("nope").is_err());
        assert!(service.encode(0, 0, "BOGUS", "METHOD_BUFFERED").is_err());
        assert!(service.encode(0, 0, "FILE_ANY_ACCESS", "BOGUS").is_err());
    }

    #[test]
    fn findings_flag_neither_method() {
        let service = IoctlService;
        let findings = service.findings(0x8000_2003);
        assert!(!findings.is_empty());
        assert!(findings.iter().any(|item| item.rule_id == "RULE-IOCTL-001"));
    }
}
