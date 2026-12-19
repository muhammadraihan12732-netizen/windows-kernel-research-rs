//! IOCTL Core
//!
//! Library untuk:
//! - Membentuk kode IOCTL.
//! - Membongkar kode IOCTL.
//! - Memvalidasi field CTL_CODE.
//! - Memeriksa kontrak ukuran buffer.
//! - Mengurai header protokol biner.
//!
//! Library ini merupakan analyzer offline.
//! Library ini tidak membuka device kernel dan tidak
//! mengirimkan permintaan IOCTL ke driver.

pub mod codes;
pub mod protocol;
pub mod validation;

pub use codes::{Access, IoctlCode, IoctlCodeError, TransferMethod};

pub use protocol::{ProtocolError, RequestHeader, PROTOCOL_VERSION, REQUEST_HEADER_LEN};

pub use validation::{
    analyze_ioctl, validate_buffer_lengths, BufferRequirements, DesignFinding, Severity,
};
