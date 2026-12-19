//! Binary protocol parser.
//!
//! Header protokol menggunakan format:
//!
//! Offset  Size  Field
//! 0       4     StructureSize
//! 4       2     Version
//! 6       2     Command
//! 8       8     RequestId
//!
//! Total: 16 bytes.

use std::error::Error;
use std::fmt;

pub const PROTOCOL_VERSION: u16 = 1;
pub const REQUEST_HEADER_LEN: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    BufferTooSmall { actual: usize, required: usize },

    DeclaredSizeTooSmall { declared: usize, minimum: usize },

    DeclaredSizeExceedsBuffer { declared: usize, actual: usize },

    UnsupportedVersion { found: u16, expected: u16 },
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferTooSmall { actual, required } => {
                write!(
                    f,
                    "Buffer terlalu kecil: {actual} byte; \
                     dibutuhkan minimal {required} byte"
                )
            }

            Self::DeclaredSizeTooSmall { declared, minimum } => {
                write!(
                    f,
                    "Declared size {declared} lebih kecil dari minimum {minimum}"
                )
            }

            Self::DeclaredSizeExceedsBuffer { declared, actual } => {
                write!(
                    f,
                    "Declared size {declared} melebihi buffer aktual {actual}"
                )
            }

            Self::UnsupportedVersion { found, expected } => {
                write!(
                    f,
                    "Versi protokol tidak didukung: {found}; \
                     versi yang diharapkan {expected}"
                )
            }
        }
    }
}

impl Error for ProtocolError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestHeader {
    pub structure_size: u32,
    pub version: u16,
    pub command: u16,
    pub request_id: u64,
}

impl RequestHeader {
    /// Membuat header standar versi protokol saat ini.
    pub fn new(command: u16, request_id: u64) -> Self {
        Self {
            structure_size: REQUEST_HEADER_LEN as u32,
            version: PROTOCOL_VERSION,
            command,
            request_id,
        }
    }

    /// Mengubah header menjadi 16 byte little-endian.
    pub fn encode(&self) -> [u8; REQUEST_HEADER_LEN] {
        let mut output = [0u8; REQUEST_HEADER_LEN];

        output[0..4].copy_from_slice(&self.structure_size.to_le_bytes());

        output[4..6].copy_from_slice(&self.version.to_le_bytes());

        output[6..8].copy_from_slice(&self.command.to_le_bytes());

        output[8..16].copy_from_slice(&self.request_id.to_le_bytes());

        output
    }

    /// Mengurai header dari buffer eksternal.
    ///
    /// Fungsi ini:
    /// - Memastikan buffer memiliki setidaknya 16 byte.
    /// - Membaca field dengan little-endian.
    /// - Memastikan declared size tidak terlalu kecil.
    /// - Memastikan declared size tidak melebihi buffer aktual.
    pub fn decode(input: &[u8]) -> Result<Self, ProtocolError> {
        if input.len() < REQUEST_HEADER_LEN {
            return Err(ProtocolError::BufferTooSmall {
                actual: input.len(),
                required: REQUEST_HEADER_LEN,
            });
        }

        let structure_size = u32::from_le_bytes(input[0..4].try_into().expect("slice length is 4"));

        let version = u16::from_le_bytes(input[4..6].try_into().expect("slice length is 2"));

        let command = u16::from_le_bytes(input[6..8].try_into().expect("slice length is 2"));

        let request_id = u64::from_le_bytes(input[8..16].try_into().expect("slice length is 8"));

        let declared = structure_size as usize;

        if declared < REQUEST_HEADER_LEN {
            return Err(ProtocolError::DeclaredSizeTooSmall {
                declared,
                minimum: REQUEST_HEADER_LEN,
            });
        }

        if declared > input.len() {
            return Err(ProtocolError::DeclaredSizeExceedsBuffer {
                declared,
                actual: input.len(),
            });
        }

        Ok(Self {
            structure_size,
            version,
            command,
            request_id,
        })
    }

    /// Memastikan versi header sesuai protokol yang digunakan.
    pub fn validate_version(&self) -> Result<(), ProtocolError> {
        if self.version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion {
                found: self.version,
                expected: PROTOCOL_VERSION,
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_round_trip() {
        let original = RequestHeader::new(0x0001, 0x1122_3344_5566_7788);

        let encoded = original.encode();
        let decoded = RequestHeader::decode(&encoded).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn reject_short_buffer() {
        let input = [0u8; 8];

        let result = RequestHeader::decode(&input);

        assert!(matches!(result, Err(ProtocolError::BufferTooSmall { .. })));
    }

    #[test]
    fn reject_invalid_declared_size() {
        let mut input = [0u8; REQUEST_HEADER_LEN];

        // structure_size = 8
        input[0..4].copy_from_slice(&8u32.to_le_bytes());

        let result = RequestHeader::decode(&input);

        assert!(matches!(
            result,
            Err(ProtocolError::DeclaredSizeTooSmall { .. })
        ));
    }

    #[test]
    fn reject_declared_size_larger_than_buffer() {
        let mut input = [0u8; REQUEST_HEADER_LEN];

        // structure_size = 32, actual buffer = 16
        input[0..4].copy_from_slice(&32u32.to_le_bytes());

        let result = RequestHeader::decode(&input);

        assert!(matches!(
            result,
            Err(ProtocolError::DeclaredSizeExceedsBuffer { .. })
        ));
    }

    #[test]
    fn reject_unsupported_version() {
        let mut header = RequestHeader::new(1, 100);
        header.version = 999;

        let result = header.validate_version();

        assert!(matches!(
            result,
            Err(ProtocolError::UnsupportedVersion { .. })
        ));
    }
}
