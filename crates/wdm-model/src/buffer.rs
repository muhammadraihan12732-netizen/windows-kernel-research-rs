//! I/O buffer method simulator.
//!
//! Menganalisis kontrak buffer berdasarkan transfer method IOCTL.
//! Tidak membaca atau menulis pointer Windows.

use ioctl_core::TransferMethod;

use std::error::Error;
use std::fmt;

/// Batas kebijakan untuk simulasi ini.
/// Ini bukan batas maksimum resmi Windows.
pub const MAX_SIMULATED_BUFFER_SIZE: usize = 1024 * 1024;

/// Peran MDL dalam direct I/O.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MdlUse {
    /// METHOD_IN_DIRECT: driver menerima data dari buffer kedua.
    DriverReads,

    /// METHOD_OUT_DIRECT: driver mengirim data melalui buffer kedua.
    DriverWrites,
}

/// Deskripsi metadata buffer.
///
/// Tidak menyimpan alamat pointer.
#[derive(Debug, Clone, Copy)]
pub struct BufferContract {
    pub input_length: usize,
    pub output_length: usize,

    /// Kapasitas system buffer jika tersedia.
    pub system_buffer_capacity: Option<usize>,

    /// Kapasitas buffer yang dideskripsikan MDL.
    pub mdl_buffer_capacity: Option<usize>,

    /// Apakah pointer input tersedia untuk METHOD_NEITHER.
    pub input_pointer_present: bool,

    /// Apakah pointer output tersedia untuk METHOD_NEITHER.
    pub output_pointer_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferAssessment {
    pub method: TransferMethod,
    pub mdl_use: Option<MdlUse>,
    pub notes: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BufferValidationError {
    InputTooLarge { actual: usize, maximum: usize },

    OutputTooLarge { actual: usize, maximum: usize },

    MissingSystemBuffer,

    SystemBufferTooSmall { actual: usize, required: usize },

    MissingMdl,

    MdlBufferTooSmall { actual: usize, required: usize },

    MissingInputPointer,

    MissingOutputPointer,
}

impl fmt::Display for BufferValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge { actual, maximum } => {
                write!(f, "Input buffer {actual} byte melebihi batas {maximum}")
            }

            Self::OutputTooLarge { actual, maximum } => {
                write!(f, "Output buffer {actual} byte melebihi batas {maximum}")
            }

            Self::MissingSystemBuffer => {
                write!(f, "System buffer tidak tersedia")
            }

            Self::SystemBufferTooSmall { actual, required } => {
                write!(
                    f,
                    "System buffer terlalu kecil: {actual}; \
                     membutuhkan {required}"
                )
            }

            Self::MissingMdl => {
                write!(f, "MDL buffer tidak tersedia")
            }

            Self::MdlBufferTooSmall { actual, required } => {
                write!(
                    f,
                    "MDL buffer terlalu kecil: {actual}; \
                     membutuhkan {required}"
                )
            }

            Self::MissingInputPointer => {
                write!(f, "Input pointer tidak tersedia")
            }

            Self::MissingOutputPointer => {
                write!(f, "Output pointer tidak tersedia")
            }
        }
    }
}

impl Error for BufferValidationError {}

/// Menganalisis kontrak buffer.
///
/// PENTING:
/// - Ini pemeriksaan metadata, bukan pointer validation.
/// - Tidak membuktikan bahwa pointer benar-benar valid.
/// - Tidak melakukan probing atau mapping MDL.
/// - Tidak mengakses memori proses.
pub fn assess_buffer_contract(
    method: TransferMethod,
    contract: BufferContract,
) -> Result<BufferAssessment, BufferValidationError> {
    if contract.input_length > MAX_SIMULATED_BUFFER_SIZE {
        return Err(BufferValidationError::InputTooLarge {
            actual: contract.input_length,
            maximum: MAX_SIMULATED_BUFFER_SIZE,
        });
    }

    if contract.output_length > MAX_SIMULATED_BUFFER_SIZE {
        return Err(BufferValidationError::OutputTooLarge {
            actual: contract.output_length,
            maximum: MAX_SIMULATED_BUFFER_SIZE,
        });
    }

    match method {
        TransferMethod::Buffered => {
            let capacity = contract
                .system_buffer_capacity
                .ok_or(BufferValidationError::MissingSystemBuffer)?;

            let required = contract.input_length.max(contract.output_length);

            if capacity < required {
                return Err(BufferValidationError::SystemBufferTooSmall {
                    actual: capacity,
                    required,
                });
            }

            Ok(BufferAssessment {
                method,
                mdl_use: None,
                notes: vec![
                    "Input dan output menggunakan system buffer.",
                    "Kapasitas simulasi harus mencakup ukuran terbesar.",
                    "Tidak ada akses langsung ke user pointer.",
                ],
            })
        }

        TransferMethod::InDirect => {
            // Untuk direct I/O, buffer pertama tetap menggunakan
            // SystemBuffer. MDL menjelaskan buffer kedua.
            let system_capacity = contract
                .system_buffer_capacity
                .ok_or(BufferValidationError::MissingSystemBuffer)?;

            if system_capacity < contract.input_length {
                return Err(BufferValidationError::SystemBufferTooSmall {
                    actual: system_capacity,
                    required: contract.input_length,
                });
            }

            let mdl_capacity = contract
                .mdl_buffer_capacity
                .ok_or(BufferValidationError::MissingMdl)?;

            if mdl_capacity < contract.output_length {
                return Err(BufferValidationError::MdlBufferTooSmall {
                    actual: mdl_capacity,
                    required: contract.output_length,
                });
            }

            Ok(BufferAssessment {
                method,
                mdl_use: Some(MdlUse::DriverReads),
                notes: vec![
                    "SystemBuffer menyimpan buffer pertama.",
                    "MDL menjelaskan buffer kedua.",
                    "Driver menggunakan buffer MDL sebagai sumber input.",
                    "Simulator tidak melakukan mapping MDL.",
                ],
            })
        }

        TransferMethod::OutDirect => {
            let system_capacity = contract
                .system_buffer_capacity
                .ok_or(BufferValidationError::MissingSystemBuffer)?;

            if system_capacity < contract.input_length {
                return Err(BufferValidationError::SystemBufferTooSmall {
                    actual: system_capacity,
                    required: contract.input_length,
                });
            }

            let mdl_capacity = contract
                .mdl_buffer_capacity
                .ok_or(BufferValidationError::MissingMdl)?;

            if mdl_capacity < contract.output_length {
                return Err(BufferValidationError::MdlBufferTooSmall {
                    actual: mdl_capacity,
                    required: contract.output_length,
                });
            }

            Ok(BufferAssessment {
                method,
                mdl_use: Some(MdlUse::DriverWrites),
                notes: vec![
                    "SystemBuffer menyimpan buffer pertama.",
                    "MDL menjelaskan buffer kedua.",
                    "Driver menggunakan buffer MDL sebagai tujuan output.",
                    "Simulator tidak melakukan mapping MDL.",
                ],
            })
        }

        TransferMethod::Neither => {
            if contract.input_length > 0 && !contract.input_pointer_present {
                return Err(BufferValidationError::MissingInputPointer);
            }

            if contract.output_length > 0 && !contract.output_pointer_present {
                return Err(BufferValidationError::MissingOutputPointer);
            }

            Ok(BufferAssessment {
                method,
                mdl_use: None,
                notes: vec![
                    "I/O Manager tidak menyediakan SystemBuffer.",
                    "I/O Manager tidak menyediakan MDL.",
                    "Pointer berasal dari konteks pemanggil.",
                    "Pemeriksaan metadata tidak membuktikan pointer aman.",
                    "Implementasi driver asli memerlukan penanganan pointer dan exception yang benar.",
                ],
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffered_contract_passes() {
        let contract = BufferContract {
            input_length: 128,
            output_length: 256,
            system_buffer_capacity: Some(256),
            mdl_buffer_capacity: None,
            input_pointer_present: false,
            output_pointer_present: false,
        };

        let result = assess_buffer_contract(TransferMethod::Buffered, contract);

        assert!(result.is_ok());
    }

    #[test]
    fn buffered_contract_rejects_small_system_buffer() {
        let contract = BufferContract {
            input_length: 128,
            output_length: 256,
            system_buffer_capacity: Some(128),
            mdl_buffer_capacity: None,
            input_pointer_present: false,
            output_pointer_present: false,
        };

        let result = assess_buffer_contract(TransferMethod::Buffered, contract);

        assert!(matches!(
            result,
            Err(BufferValidationError::SystemBufferTooSmall { .. })
        ));
    }

    #[test]
    fn in_direct_uses_mdl_for_driver_input() {
        let contract = BufferContract {
            input_length: 64,
            output_length: 512,
            system_buffer_capacity: Some(64),
            mdl_buffer_capacity: Some(512),
            input_pointer_present: false,
            output_pointer_present: false,
        };

        let assessment = assess_buffer_contract(TransferMethod::InDirect, contract).unwrap();

        assert_eq!(assessment.mdl_use, Some(MdlUse::DriverReads));
    }

    #[test]
    fn out_direct_uses_mdl_for_driver_output() {
        let contract = BufferContract {
            input_length: 64,
            output_length: 512,
            system_buffer_capacity: Some(64),
            mdl_buffer_capacity: Some(512),
            input_pointer_present: false,
            output_pointer_present: false,
        };

        let assessment = assess_buffer_contract(TransferMethod::OutDirect, contract).unwrap();

        assert_eq!(assessment.mdl_use, Some(MdlUse::DriverWrites));
    }

    #[test]
    fn direct_io_rejects_missing_mdl() {
        let contract = BufferContract {
            input_length: 64,
            output_length: 512,
            system_buffer_capacity: Some(64),
            mdl_buffer_capacity: None,
            input_pointer_present: false,
            output_pointer_present: false,
        };

        let result = assess_buffer_contract(TransferMethod::OutDirect, contract);

        assert_eq!(result, Err(BufferValidationError::MissingMdl));
    }

    #[test]
    fn neither_rejects_missing_input_pointer() {
        let contract = BufferContract {
            input_length: 16,
            output_length: 0,
            system_buffer_capacity: None,
            mdl_buffer_capacity: None,
            input_pointer_present: false,
            output_pointer_present: false,
        };

        let result = assess_buffer_contract(TransferMethod::Neither, contract);

        assert_eq!(result, Err(BufferValidationError::MissingInputPointer));
    }

    #[test]
    fn reject_buffer_above_lab_limit() {
        let contract = BufferContract {
            input_length: MAX_SIMULATED_BUFFER_SIZE + 1,
            output_length: 0,
            system_buffer_capacity: Some(MAX_SIMULATED_BUFFER_SIZE + 1),
            mdl_buffer_capacity: None,
            input_pointer_present: false,
            output_pointer_present: false,
        };

        let result = assess_buffer_contract(TransferMethod::Buffered, contract);

        assert!(matches!(
            result,
            Err(BufferValidationError::InputTooLarge { .. })
        ));
    }
}
