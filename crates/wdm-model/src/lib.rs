//! Windows Driver Model Research Simulator.
//!
//! Memodelkan konsep dasar:
//! - IRP
//! - IO_STACK_LOCATION
//! - Major function codes
//! - Device object metadata
//! - IOCTL access checks
//! - I/O buffer methods
//! - Dispatch routine
//! - IRP completion lifecycle
//!
//! PENTING:
//! Ini adalah simulator Rust di user mode.
//! Tidak membuat DEVICE_OBJECT Windows sungguhan.
//! Tidak membuat DRIVER_OBJECT.
//! Tidak mendaftarkan dispatch routine ke kernel.
//! Tidak mengirim IOCTL ke driver Windows.

pub mod buffer;
pub mod device;
pub mod dispatch;
pub mod irp;

pub use buffer::{
    assess_buffer_contract, BufferAssessment, BufferContract, BufferValidationError, MdlUse,
    MAX_SIMULATED_BUFFER_SIZE,
};

pub use device::{AuthorizationError, DeviceObject, DeviceSecurityPolicy, OpenHandleAccess};

pub use dispatch::{
    dispatch_buffered_ioctl, FILE_DEVICE_RESEARCH, IOCTL_RESEARCH_ECHO, IOCTL_RESEARCH_GET_VERSION,
};

pub use irp::{
    IoStatusBlock, IoStatusCode, Irp, IrpLifecycleError, IrpStackLocation, IrpState, MajorFunction,
    RequestorMode,
};
