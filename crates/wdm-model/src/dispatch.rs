//! Buffered IOCTL dispatch simulator.
//!
//! Memproses dua perintah dummy:
//! - GET_VERSION
//! - ECHO
//!
//! Tidak memanggil DeviceIoControl Windows.
//! Tidak membuka handle device.
//! Tidak meneruskan permintaan ke kernel.

use ioctl_core::{IoctlCode, TransferMethod};

use crate::buffer::{assess_buffer_contract, BufferContract};

use crate::device::{AuthorizationError, DeviceObject, OpenHandleAccess};

use crate::irp::{IoStatusCode, Irp, IrpLifecycleError, MajorFunction};

/// DeviceType vendor-defined untuk laboratorium.
pub const FILE_DEVICE_RESEARCH: u16 = 0x8000;

/// GET_VERSION:
/// DeviceType 0x8000
/// Access     FILE_READ_ACCESS
/// Function   0x800
/// Method     METHOD_BUFFERED
pub const IOCTL_RESEARCH_GET_VERSION: u32 =
    ((FILE_DEVICE_RESEARCH as u32) << 16) | (1u32 << 14) | (0x0800u32 << 2) | 0u32;

/// ECHO:
/// DeviceType 0x8000
/// Access     FILE_READ_WRITE_ACCESS
/// Function   0x801
/// Method     METHOD_BUFFERED
pub const IOCTL_RESEARCH_ECHO: u32 =
    ((FILE_DEVICE_RESEARCH as u32) << 16) | (3u32 << 14) | (0x0801u32 << 2) | 0u32;

/// Batas khusus command ECHO pada simulator.
pub const MAX_ECHO_SIZE: usize = 4096;

/// Versi driver dummy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverVersion {
    pub major: u16,
    pub minor: u16,
    pub protocol_version: u32,
}

impl DriverVersion {
    pub const fn current() -> Self {
        Self {
            major: 1,
            minor: 0,
            protocol_version: 1,
        }
    }

    /// Menghasilkan format biner little-endian sepanjang 8 byte.
    pub fn encode(self) -> [u8; 8] {
        let mut output = [0u8; 8];

        output[0..2].copy_from_slice(&self.major.to_le_bytes());

        output[2..4].copy_from_slice(&self.minor.to_le_bytes());

        output[4..8].copy_from_slice(&self.protocol_version.to_le_bytes());

        output
    }
}

fn complete(
    irp: &mut Irp,
    status: IoStatusCode,
    information: usize,
) -> Result<(), IrpLifecycleError> {
    irp.complete(status, information)
}

fn map_authorization_error(error: AuthorizationError) -> IoStatusCode {
    match error {
        AuthorizationError::DeviceTypeMismatch => IoStatusCode::DeviceTypeMismatch,

        AuthorizationError::RequestorModeDenied
        | AuthorizationError::AuthenticationRequired
        | AuthorizationError::ReadAccessRequired
        | AuthorizationError::WriteAccessRequired
        | AuthorizationError::ReadWriteAccessRequired => IoStatusCode::AccessDenied,
    }
}

/// Menjalankan simulasi buffered IOCTL.
///
/// Parameter `input` dan `output` adalah slice/vector Rust
/// biasa di user mode, bukan pointer dari IRP kernel.
///
/// Penggunaan:
/// - Buat IRP.
/// - Kirim IRP ke simulator.
/// - Periksa IoStatus.
/// - Periksa output.
pub fn dispatch_buffered_ioctl(
    device: &DeviceObject,
    irp: &mut Irp,
    handle_access: OpenHandleAccess,
    input: &[u8],
    output_capacity: usize,
    output: &mut Vec<u8>,
) -> Result<(), IrpLifecycleError> {
    // Langkah 1: IRP hanya dapat didispatch satu kali.
    irp.mark_dispatched()?;
    output.clear();

    let stack = irp.stack_location();

    // Langkah 2: periksa major function.
    if stack.major_function != MajorFunction::DeviceControl {
        return complete(irp, IoStatusCode::InvalidDeviceRequest, 0);
    }

    // Langkah 3: pastikan kode kontrol tersedia.
    let raw_code = match stack.control_code {
        Some(code) => code,
        None => {
            return complete(irp, IoStatusCode::InvalidParameter, 0);
        }
    };

    // Langkah 4: cocokkan panjang aktual dengan metadata IRP.
    if stack.input_buffer_length != input.len() || stack.output_buffer_length != output_capacity {
        return complete(irp, IoStatusCode::InvalidParameter, 0);
    }

    // Langkah 5: decode kode kontrol.
    let code = IoctlCode::decode(raw_code);

    // Langkah 6: periksa device dan access policy.
    if let Err(error) = device.authorize_ioctl(&code, irp.requestor_mode, handle_access) {
        return complete(irp, map_authorization_error(error), 0);
    }

    // Langkah 7: simulator dispatch ini hanya mendukung
    // METHOD_BUFFERED.
    if code.method() != TransferMethod::Buffered {
        return complete(irp, IoStatusCode::NotSupported, 0);
    }

    // Langkah 8: validasi kontrak buffer.
    //
    // Pada METHOD_BUFFERED, kapasitas buffer simulasi
    // minimal harus mencakup ukuran input atau output terbesar.
    let system_capacity = input.len().max(output_capacity);

    let contract = BufferContract {
        input_length: input.len(),
        output_length: output_capacity,
        system_buffer_capacity: Some(system_capacity),
        mdl_buffer_capacity: None,
        input_pointer_present: false,
        output_pointer_present: false,
    };

    if assess_buffer_contract(code.method(), contract).is_err() {
        return complete(irp, IoStatusCode::InvalidBuffer, 0);
    }

    // Langkah 9: dispatch berdasarkan kode penuh 32-bit.
    //
    // Microsoft menyarankan pemeriksaan seluruh nilai IOCTL,
    // bukan hanya mengambil function field.
    match raw_code {
        IOCTL_RESEARCH_GET_VERSION => {
            // GET_VERSION tidak membutuhkan input.
            if !input.is_empty() {
                return complete(irp, IoStatusCode::InvalidParameter, 0);
            }

            let response = DriverVersion::current().encode();

            if output_capacity < response.len() {
                return complete(irp, IoStatusCode::BufferTooSmall, 0);
            }

            output.extend_from_slice(&response);

            complete(irp, IoStatusCode::Success, response.len())
        }

        IOCTL_RESEARCH_ECHO => {
            if input.len() > MAX_ECHO_SIZE {
                return complete(irp, IoStatusCode::InvalidParameter, 0);
            }

            if output_capacity < input.len() {
                return complete(irp, IoStatusCode::BufferTooSmall, 0);
            }

            output.extend_from_slice(input);

            complete(irp, IoStatusCode::Success, output.len())
        }

        _ => complete(irp, IoStatusCode::NotSupported, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::device::DeviceSecurityPolicy;

    use crate::irp::{IrpStackLocation, IrpState, RequestorMode};

    fn device() -> DeviceObject {
        DeviceObject::new(
            "\\Device\\ResearchLab",
            FILE_DEVICE_RESEARCH,
            DeviceSecurityPolicy::default(),
        )
    }

    fn make_irp(code: u32, input_length: usize, output_length: usize) -> Irp {
        Irp::new(
            9001,
            RequestorMode::User,
            IrpStackLocation::device_control(code, input_length, output_length),
        )
    }

    #[test]
    fn get_version_returns_eight_bytes() {
        let mut irp = make_irp(IOCTL_RESEARCH_GET_VERSION, 0, 8);

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_only(),
            &[],
            8,
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.state(), IrpState::Completed);
        assert_eq!(irp.io_status.status, IoStatusCode::Success);
        assert_eq!(irp.io_status.information, 8);
        assert_eq!(output.len(), 8);

        assert_eq!(&output[0..2], &1u16.to_le_bytes());
        assert_eq!(&output[2..4], &0u16.to_le_bytes());
        assert_eq!(&output[4..8], &1u32.to_le_bytes());
    }

    #[test]
    fn echo_returns_same_data() {
        let input = b"Rust WDM research lab";

        let mut irp = make_irp(IOCTL_RESEARCH_ECHO, input.len(), input.len());

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_write(),
            input,
            input.len(),
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.io_status.status, IoStatusCode::Success);
        assert_eq!(output, input);
        assert_eq!(irp.io_status.information, input.len());
    }

    #[test]
    fn echo_requires_write_and_read_access() {
        let input = b"access test";

        let mut irp = make_irp(IOCTL_RESEARCH_ECHO, input.len(), input.len());

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_only(),
            input,
            input.len(),
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.io_status.status, IoStatusCode::AccessDenied);

        assert!(output.is_empty());
    }

    #[test]
    fn get_version_rejects_small_output() {
        let mut irp = make_irp(IOCTL_RESEARCH_GET_VERSION, 0, 4);

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_only(),
            &[],
            4,
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.io_status.status, IoStatusCode::BufferTooSmall);

        assert!(output.is_empty());
    }

    #[test]
    fn unsupported_code_is_rejected() {
        let mut irp = make_irp(0x80006004, 0, 8);

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_only(),
            &[],
            8,
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.io_status.status, IoStatusCode::NotSupported);
    }

    #[test]
    fn non_device_control_irp_is_rejected() {
        let mut irp = Irp::new(
            9002,
            RequestorMode::User,
            IrpStackLocation::new(MajorFunction::Read, 0, None, 0, 8),
        );

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_only(),
            &[],
            8,
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.io_status.status, IoStatusCode::InvalidDeviceRequest);
    }

    #[test]
    fn input_length_mismatch_is_rejected() {
        let mut irp = make_irp(IOCTL_RESEARCH_ECHO, 20, 20);

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_write(),
            b"short",
            20,
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.io_status.status, IoStatusCode::InvalidParameter);
    }

    #[test]
    fn echo_rejects_oversized_data() {
        let input = vec![0x41; MAX_ECHO_SIZE + 1];

        let mut irp = make_irp(IOCTL_RESEARCH_ECHO, input.len(), input.len());

        let mut output = Vec::new();

        dispatch_buffered_ioctl(
            &device(),
            &mut irp,
            OpenHandleAccess::read_write(),
            &input,
            input.len(),
            &mut output,
        )
        .unwrap();

        assert_eq!(irp.io_status.status, IoStatusCode::InvalidParameter);
    }
}
