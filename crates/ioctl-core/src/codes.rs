//! IOCTL code encoder and decoder.
//!
//! Membuat dan membaca nilai CTL_CODE 32-bit.
//! Tidak melakukan komunikasi langsung dengan driver Windows.

use std::error::Error;
use std::fmt;

/// Transfer method yang digunakan oleh IOCTL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TransferMethod {
    Buffered = 0,
    InDirect = 1,
    OutDirect = 2,
    Neither = 3,
}

impl TransferMethod {
    pub const fn bits(self) -> u8 {
        self as u8
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Buffered => "METHOD_BUFFERED",
            Self::InDirect => "METHOD_IN_DIRECT",
            Self::OutDirect => "METHOD_OUT_DIRECT",
            Self::Neither => "METHOD_NEITHER",
        }
    }
}

impl TryFrom<u8> for TransferMethod {
    type Error = IoctlCodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Buffered),
            1 => Ok(Self::InDirect),
            2 => Ok(Self::OutDirect),
            3 => Ok(Self::Neither),
            other => Err(IoctlCodeError::InvalidMethod(other)),
        }
    }
}

/// Access permission pada CTL_CODE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Access {
    Any = 0,
    Read = 1,
    Write = 2,
    ReadWrite = 3,
}

impl Access {
    pub const fn bits(self) -> u8 {
        self as u8
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Any => "FILE_ANY_ACCESS",
            Self::Read => "FILE_READ_ACCESS",
            Self::Write => "FILE_WRITE_ACCESS",
            Self::ReadWrite => "FILE_READ_WRITE",
        }
    }
}

impl TryFrom<u8> for Access {
    type Error = IoctlCodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Any),
            1 => Ok(Self::Read),
            2 => Ok(Self::Write),
            3 => Ok(Self::ReadWrite),
            other => Err(IoctlCodeError::InvalidAccess(other)),
        }
    }
}

/// Error ketika field kode IOCTL tidak valid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IoctlCodeError {
    DeviceTypeOutOfRange(u32),
    FunctionOutOfRange(u32),
    InvalidMethod(u8),
    InvalidAccess(u8),
}

impl fmt::Display for IoctlCodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceTypeOutOfRange(value) => {
                write!(f, "DeviceType {value:#X} melebihi batas 16-bit")
            }

            Self::FunctionOutOfRange(value) => {
                write!(f, "Function {value:#X} melebihi batas 12-bit")
            }

            Self::InvalidMethod(value) => {
                write!(f, "Transfer method tidak valid: {value}")
            }

            Self::InvalidAccess(value) => {
                write!(f, "Access field tidak valid: {value}")
            }
        }
    }
}

impl Error for IoctlCodeError {}

/// Representasi terstruktur dari CTL_CODE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IoctlCode {
    device_type: u16,
    function: u16,
    access: Access,
    method: TransferMethod,
}

impl IoctlCode {
    /// Membentuk kode IOCTL dari masing-masing field.
    ///
    /// DeviceType harus muat dalam 16 bit.
    /// Function harus muat dalam 12 bit.
    pub fn new(
        device_type: u32,
        function: u32,
        access: Access,
        method: TransferMethod,
    ) -> Result<Self, IoctlCodeError> {
        if device_type > u16::MAX as u32 {
            return Err(IoctlCodeError::DeviceTypeOutOfRange(device_type));
        }

        if function > 0x0FFF {
            return Err(IoctlCodeError::FunctionOutOfRange(function));
        }

        Ok(Self {
            device_type: device_type as u16,
            function: function as u16,
            access,
            method,
        })
    }

    /// Membaca kode 32-bit dan memisahkan setiap field.
    ///
    /// Seluruh kombinasi bit 2-bit Access dan Method valid
    /// secara representasi, sehingga decoding tidak gagal.
    pub fn decode(raw: u32) -> Self {
        let device_type = ((raw >> 16) & 0xFFFF) as u16;
        let access_bits = ((raw >> 14) & 0x03) as u8;
        let function = ((raw >> 2) & 0x0FFF) as u16;
        let method_bits = (raw & 0x03) as u8;

        let access =
            Access::try_from(access_bits).expect("2-bit access selalu memiliki nilai 0..=3");

        let method = TransferMethod::try_from(method_bits)
            .expect("2-bit method selalu memiliki nilai 0..=3");

        Self {
            device_type,
            function,
            access,
            method,
        }
    }

    /// Menghasilkan kembali kode CTL_CODE 32-bit.
    pub fn encode(&self) -> u32 {
        ((self.device_type as u32) << 16)
            | ((self.access.bits() as u32) << 14)
            | ((self.function as u32) << 2)
            | (self.method.bits() as u32)
    }

    pub const fn device_type(&self) -> u16 {
        self.device_type
    }

    pub const fn function(&self) -> u16 {
        self.function
    }

    pub const fn access(&self) -> Access {
        self.access
    }

    pub const fn method(&self) -> TransferMethod {
        self.method
    }

    /// Menghasilkan representasi hexadecimal.
    pub fn to_hex(&self) -> String {
        format!("0x{:08X}", self.encode())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_round_trip() {
        let original =
            IoctlCode::new(0x8000, 0x0800, Access::Read, TransferMethod::Buffered).unwrap();

        let raw = original.encode();
        let decoded = IoctlCode::decode(raw);

        assert_eq!(original, decoded);
    }

    #[test]
    fn verify_bit_layout() {
        let code = IoctlCode::new(0x8000, 0x0800, Access::Read, TransferMethod::Buffered).unwrap();

        let raw = code.encode();

        assert_eq!((raw >> 16) & 0xFFFF, 0x8000);
        assert_eq!((raw >> 14) & 0x03, 1);
        assert_eq!((raw >> 2) & 0x0FFF, 0x0800);
        assert_eq!(raw & 0x03, 0);
    }

    #[test]
    fn reject_device_type_overflow() {
        let result = IoctlCode::new(0x1_0000, 0x0800, Access::Read, TransferMethod::Buffered);

        assert!(result.is_err());
    }

    #[test]
    fn reject_function_overflow() {
        let result = IoctlCode::new(0x8000, 0x1000, Access::Read, TransferMethod::Buffered);

        assert!(result.is_err());
    }

    #[test]
    fn decode_neither_method() {
        let code = IoctlCode::new(0x8000, 0x0800, Access::Any, TransferMethod::Neither).unwrap();

        let decoded = IoctlCode::decode(code.encode());

        assert_eq!(decoded.method(), TransferMethod::Neither);
    }
}
