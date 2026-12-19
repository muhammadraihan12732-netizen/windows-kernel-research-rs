//! IRP model.
//!
//! Model konseptual I/O Request Packet.
//! Representasi ini tidak memiliki layout ABI Windows dan
//! tidak boleh digunakan sebagai pengganti struktur IRP kernel.

use std::error::Error;
use std::fmt;

/// IRP major function codes yang sering ditemui.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MajorFunction {
    Create,
    Close,
    Read,
    Write,
    QueryInformation,
    SetInformation,
    DeviceControl,
    InternalDeviceControl,
    Cleanup,
    Power,
    Pnp,
    Other(u8),
}

impl MajorFunction {
    /// Mengembalikan nilai numerik major function.
    pub const fn as_raw(self) -> u8 {
        match self {
            Self::Create => 0x00,
            Self::Close => 0x02,
            Self::Read => 0x03,
            Self::Write => 0x04,
            Self::QueryInformation => 0x05,
            Self::SetInformation => 0x06,
            Self::DeviceControl => 0x0E,
            Self::InternalDeviceControl => 0x0F,
            Self::Cleanup => 0x12,
            Self::Power => 0x16,
            Self::Pnp => 0x1B,
            Self::Other(value) => value,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Create => "IRP_MJ_CREATE",
            Self::Close => "IRP_MJ_CLOSE",
            Self::Read => "IRP_MJ_READ",
            Self::Write => "IRP_MJ_WRITE",
            Self::QueryInformation => "IRP_MJ_QUERY_INFORMATION",
            Self::SetInformation => "IRP_MJ_SET_INFORMATION",
            Self::DeviceControl => "IRP_MJ_DEVICE_CONTROL",
            Self::InternalDeviceControl => "IRP_MJ_INTERNAL_DEVICE_CONTROL",
            Self::Cleanup => "IRP_MJ_CLEANUP",
            Self::Power => "IRP_MJ_POWER",
            Self::Pnp => "IRP_MJ_PNP",
            Self::Other(_) => "IRP_MJ_OTHER",
        }
    }

    pub fn from_raw(value: u8) -> Self {
        match value {
            0x00 => Self::Create,
            0x02 => Self::Close,
            0x03 => Self::Read,
            0x04 => Self::Write,
            0x05 => Self::QueryInformation,
            0x06 => Self::SetInformation,
            0x0E => Self::DeviceControl,
            0x0F => Self::InternalDeviceControl,
            0x12 => Self::Cleanup,
            0x16 => Self::Power,
            0x1B => Self::Pnp,
            other => Self::Other(other),
        }
    }
}

/// Mode dari pemanggil operasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestorMode {
    User,
    Kernel,
}

/// Status konseptual dari suatu operasi I/O.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoStatusCode {
    NotSet,
    Success,
    Pending,
    InvalidDeviceRequest,
    InvalidParameter,
    BufferTooSmall,
    InvalidBuffer,
    AccessDenied,
    NotSupported,
    DeviceTypeMismatch,
    InternalError,
}

impl IoStatusCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotSet => "NOT_SET",
            Self::Success => "SUCCESS",
            Self::Pending => "PENDING",
            Self::InvalidDeviceRequest => "INVALID_DEVICE_REQUEST",
            Self::InvalidParameter => "INVALID_PARAMETER",
            Self::BufferTooSmall => "BUFFER_TOO_SMALL",
            Self::InvalidBuffer => "INVALID_BUFFER",
            Self::AccessDenied => "ACCESS_DENIED",
            Self::NotSupported => "NOT_SUPPORTED",
            Self::DeviceTypeMismatch => "DEVICE_TYPE_MISMATCH",
            Self::InternalError => "INTERNAL_ERROR",
        }
    }
}

/// Representasi I/O status block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IoStatusBlock {
    pub status: IoStatusCode,
    pub information: usize,
}

impl Default for IoStatusBlock {
    fn default() -> Self {
        Self {
            status: IoStatusCode::NotSet,
            information: 0,
        }
    }
}

/// Status lifecycle simulator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrpState {
    Created,
    Dispatched,
    Pending,
    Completed,
}

/// Representasi satu IO_STACK_LOCATION.
///
/// Pada WDM sungguhan, suatu IRP dapat memiliki beberapa
/// stack location untuk driver-driver dalam sebuah stack.
#[derive(Debug, Clone, Copy)]
pub struct IrpStackLocation {
    pub major_function: MajorFunction,
    pub minor_function: u8,
    pub control_code: Option<u32>,
    pub input_buffer_length: usize,
    pub output_buffer_length: usize,
}

impl IrpStackLocation {
    pub fn new(
        major_function: MajorFunction,
        minor_function: u8,
        control_code: Option<u32>,
        input_buffer_length: usize,
        output_buffer_length: usize,
    ) -> Self {
        Self {
            major_function,
            minor_function,
            control_code,
            input_buffer_length,
            output_buffer_length,
        }
    }

    pub fn device_control(
        control_code: u32,
        input_buffer_length: usize,
        output_buffer_length: usize,
    ) -> Self {
        Self::new(
            MajorFunction::DeviceControl,
            0,
            Some(control_code),
            input_buffer_length,
            output_buffer_length,
        )
    }
}

#[derive(Debug)]
pub struct Irp {
    pub id: u64,
    pub requestor_mode: RequestorMode,
    pub io_status: IoStatusBlock,

    stack_location: IrpStackLocation,
    state: IrpState,
}

impl Irp {
    pub fn new(id: u64, requestor_mode: RequestorMode, stack_location: IrpStackLocation) -> Self {
        Self {
            id,
            requestor_mode,
            io_status: IoStatusBlock::default(),
            stack_location,
            state: IrpState::Created,
        }
    }

    pub const fn state(&self) -> IrpState {
        self.state
    }

    pub const fn stack_location(&self) -> IrpStackLocation {
        self.stack_location
    }

    /// Memulai proses dispatch.
    pub fn mark_dispatched(&mut self) -> Result<(), IrpLifecycleError> {
        if self.state != IrpState::Created {
            return Err(IrpLifecycleError::InvalidTransition {
                from: self.state,
                to: IrpState::Dispatched,
            });
        }

        self.state = IrpState::Dispatched;
        Ok(())
    }

    /// Menandai permintaan sebagai pending.
    ///
    /// Dalam driver sungguhan, STATUS_PENDING digunakan untuk
    /// operasi yang belum selesai ketika dispatch routine kembali.
    pub fn mark_pending(&mut self) -> Result<(), IrpLifecycleError> {
        if self.state != IrpState::Dispatched {
            return Err(IrpLifecycleError::InvalidTransition {
                from: self.state,
                to: IrpState::Pending,
            });
        }

        self.state = IrpState::Pending;
        self.io_status.status = IoStatusCode::Pending;
        self.io_status.information = 0;

        Ok(())
    }

    /// Menyelesaikan IRP dalam simulator.
    pub fn complete(
        &mut self,
        status: IoStatusCode,
        information: usize,
    ) -> Result<(), IrpLifecycleError> {
        match self.state {
            IrpState::Dispatched | IrpState::Pending => {}
            current => {
                return Err(IrpLifecycleError::InvalidTransition {
                    from: current,
                    to: IrpState::Completed,
                });
            }
        }

        if status == IoStatusCode::Pending {
            return Err(IrpLifecycleError::PendingCannotComplete);
        }

        if status != IoStatusCode::Success && information != 0 {
            return Err(IrpLifecycleError::ErrorWithNonZeroInformation);
        }

        self.io_status = IoStatusBlock {
            status,
            information,
        };

        self.state = IrpState::Completed;

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrpLifecycleError {
    InvalidTransition { from: IrpState, to: IrpState },
    PendingCannotComplete,
    ErrorWithNonZeroInformation,
}

impl fmt::Display for IrpLifecycleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTransition { from, to } => {
                write!(f, "Transisi IRP tidak valid: {from:?} -> {to:?}")
            }

            Self::PendingCannotComplete => {
                write!(f, "Status Pending bukan status penyelesaian akhir")
            }

            Self::ErrorWithNonZeroInformation => {
                write!(f, "Information harus 0 untuk status error pada simulator")
            }
        }
    }
}

impl Error for IrpLifecycleError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_irp() -> Irp {
        Irp::new(
            1001,
            RequestorMode::User,
            IrpStackLocation::device_control(0x80006000, 0, 8),
        )
    }

    #[test]
    fn irp_starts_created() {
        let irp = sample_irp();
        assert_eq!(irp.state(), IrpState::Created);
    }

    #[test]
    fn irp_can_be_dispatched() {
        let mut irp = sample_irp();

        assert!(irp.mark_dispatched().is_ok());
        assert_eq!(irp.state(), IrpState::Dispatched);
    }

    #[test]
    fn irp_can_be_completed() {
        let mut irp = sample_irp();

        irp.mark_dispatched().unwrap();

        irp.complete(IoStatusCode::Success, 8).unwrap();

        assert_eq!(irp.state(), IrpState::Completed);
        assert_eq!(irp.io_status.status, IoStatusCode::Success);
        assert_eq!(irp.io_status.information, 8);
    }

    #[test]
    fn cannot_complete_twice() {
        let mut irp = sample_irp();

        irp.mark_dispatched().unwrap();
        irp.complete(IoStatusCode::Success, 8).unwrap();

        let result = irp.complete(IoStatusCode::Success, 8);

        assert!(result.is_err());
    }

    #[test]
    fn pending_requires_dispatched_state() {
        let mut irp = sample_irp();

        assert!(irp.mark_pending().is_err());

        irp.mark_dispatched().unwrap();
        assert!(irp.mark_pending().is_ok());
        assert_eq!(irp.state(), IrpState::Pending);
    }

    #[test]
    fn raw_major_function_round_trip() {
        let major = MajorFunction::DeviceControl;

        assert_eq!(major.as_raw(), 0x0E);
        assert_eq!(MajorFunction::from_raw(0x0E), MajorFunction::DeviceControl);
    }
}
