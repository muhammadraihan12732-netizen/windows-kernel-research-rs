//! IOCTL security design validator.
//!
//! Pemeriksaan ini bersifat statis.
//! Hasilnya adalah indikator untuk ditinjau, bukan bukti
//! bahwa sebuah driver rentan.

use crate::codes::{Access, IoctlCode, TransferMethod};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    High,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warning => "WARNING",
            Self::High => "HIGH",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DesignFinding {
    pub rule_id: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub description: &'static str,
    pub recommendation: &'static str,
}

/// Menganalisis desain sebuah kode IOCTL.
///
/// Tidak melakukan pemeriksaan terhadap implementasi driver.
/// Pemeriksaan implementasi harus dilakukan melalui source review,
/// pengujian driver yang sah, dan analisis forensik.
pub fn analyze_ioctl(code: &IoctlCode) -> Vec<DesignFinding> {
    let mut findings = Vec::new();

    // RULE-IOCTL-001:
    // METHOD_NEITHER tidak menyediakan buffer system-managed
    // seperti METHOD_BUFFERED.
    if code.method() == TransferMethod::Neither {
        findings.push(DesignFinding {
            rule_id: "RULE-IOCTL-001",
            severity: Severity::High,
            title: "METHOD_NEITHER requires strict pointer validation",
            description: "Method ini menggunakan alamat buffer dari konteks pemanggil. \
                 Decoding IOCTL saja tidak membuktikan bahwa alamat tersebut \
                 valid, dapat diakses, atau aman untuk digunakan.",
            recommendation: "Tinjau validasi pointer, probing, exception handling, \
                 requestor mode, dan lifetime buffer pada implementasi driver. \
                 Pertimbangkan METHOD_BUFFERED atau direct I/O bila sesuai.",
        });
    }

    // RULE-IOCTL-002:
    // FILE_ANY_ACCESS tidak membatasi permintaan berdasarkan hak
    // read/write file pada level IOCTL.
    if code.access() == Access::Any {
        findings.push(DesignFinding {
            rule_id: "RULE-IOCTL-002",
            severity: Severity::Warning,
            title: "IOCTL uses FILE_ANY_ACCESS",
            description: "IOCTL tidak mensyaratkan hak FILE_READ_ACCESS atau \
                 FILE_WRITE_ACCESS pada field Access.",
            recommendation: "Pastikan Device Object ACL dan pemeriksaan otorisasi \
                 pada dispatch handler membatasi pemanggil sesuai kebutuhan.",
        });
    }

    // RULE-IOCTL-003:
    // Microsoft menetapkan rentang function vendor-defined 0x800..=0xFFF.
    if code.function() < 0x0800 {
        findings.push(DesignFinding {
            rule_id: "RULE-IOCTL-003",
            severity: Severity::Info,
            title: "Function code is in the system-defined range",
            description: "Function code berada di bawah 0x800. Nilai ini termasuk \
                 rentang yang dicadangkan untuk penggunaan system-defined.",
            recommendation: "Untuk IOCTL privat vendor-defined, gunakan rentang function \
                 0x800 sampai 0xFFF dan device type vendor-defined yang sesuai.",
        });
    }

    // RULE-IOCTL-004:
    // DeviceType vendor-defined berada pada 0x8000..=0xFFFF.
    if code.device_type() < 0x8000 {
        findings.push(DesignFinding {
            rule_id: "RULE-IOCTL-004",
            severity: Severity::Info,
            title: "DeviceType is in the system-defined range",
            description: "DeviceType berada di bawah 0x8000.",
            recommendation: "Gunakan DeviceType vendor-defined untuk protokol perangkat \
                 privat, sesuai aturan penomoran Windows.",
        });
    }

    if findings.is_empty() {
        findings.push(DesignFinding {
            rule_id: "RULE-IOCTL-000",
            severity: Severity::Info,
            title: "No basic design warning detected",
            description: "Pemeriksaan field dasar tidak menemukan pola yang \
                 ditandai oleh validator ini.",
            recommendation: "Tetap tinjau ACL, dispatch handler, validasi ukuran buffer, \
                 lifetime request, dan otorisasi pada implementasi driver.",
        });
    }

    findings
}

#[derive(Debug, Clone, Copy)]
pub struct BufferRequirements {
    pub minimum_input: usize,
    pub minimum_output: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BufferValidationError {
    InputTooSmall { actual: usize, required: usize },
    OutputTooSmall { actual: usize, required: usize },
}

impl std::fmt::Display for BufferValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InputTooSmall { actual, required } => {
                write!(
                    f,
                    "Input buffer terlalu kecil: {actual}; minimum {required}"
                )
            }

            Self::OutputTooSmall { actual, required } => {
                write!(
                    f,
                    "Output buffer terlalu kecil: {actual}; minimum {required}"
                )
            }
        }
    }
}

impl std::error::Error for BufferValidationError {}

/// Memeriksa ukuran buffer berdasarkan kontrak protokol.
///
/// Catatan: pemeriksaan panjang buffer tidak membuktikan bahwa
/// pointer kernel/user valid. Fungsi ini juga tidak mengakses
/// memori Windows.
pub fn validate_buffer_lengths(
    input_length: usize,
    output_length: usize,
    requirements: BufferRequirements,
) -> Result<(), BufferValidationError> {
    if input_length < requirements.minimum_input {
        return Err(BufferValidationError::InputTooSmall {
            actual: input_length,
            required: requirements.minimum_input,
        });
    }

    if output_length < requirements.minimum_output {
        return Err(BufferValidationError::OutputTooSmall {
            actual: output_length,
            required: requirements.minimum_output,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neither_method_generates_high_finding() {
        let code = IoctlCode::new(0x8000, 0x0800, Access::Read, TransferMethod::Neither).unwrap();

        let findings = analyze_ioctl(&code);

        assert!(findings.iter().any(|finding| {
            finding.rule_id == "RULE-IOCTL-001" && finding.severity == Severity::High
        }));
    }

    #[test]
    fn any_access_generates_warning() {
        let code = IoctlCode::new(0x8000, 0x0800, Access::Any, TransferMethod::Buffered).unwrap();

        let findings = analyze_ioctl(&code);

        assert!(findings
            .iter()
            .any(|finding| { finding.rule_id == "RULE-IOCTL-002" }));
    }

    #[test]
    fn valid_buffer_lengths_pass() {
        let requirements = BufferRequirements {
            minimum_input: 16,
            minimum_output: 8,
        };

        let result = validate_buffer_lengths(32, 16, requirements);

        assert!(result.is_ok());
    }

    #[test]
    fn small_input_buffer_fails() {
        let requirements = BufferRequirements {
            minimum_input: 16,
            minimum_output: 8,
        };

        let result = validate_buffer_lengths(8, 16, requirements);

        assert!(matches!(
            result,
            Err(BufferValidationError::InputTooSmall { .. })
        ));
    }

    #[test]
    fn small_output_buffer_fails() {
        let requirements = BufferRequirements {
            minimum_input: 8,
            minimum_output: 16,
        };

        let result = validate_buffer_lengths(16, 4, requirements);

        assert!(matches!(
            result,
            Err(BufferValidationError::OutputTooSmall { .. })
        ));
    }
}
