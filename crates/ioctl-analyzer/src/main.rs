use clap::{Parser, Subcommand, ValueEnum};

use ioctl_core::{analyze_ioctl, Access, IoctlCode, Severity, TransferMethod};

use std::error::Error;
use std::process;

#[derive(Parser, Debug)]
#[command(
    name = "ioctl-analyzer",
    version,
    about = "Offline Windows IOCTL Encoder, Decoder, and Design Analyzer"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Membuat kode CTL_CODE dari field komponennya.
    Encode {
        #[arg(long, value_parser = parse_u32_auto)]
        device_type: u32,

        #[arg(long, value_parser = parse_u32_auto)]
        function: u32,

        #[arg(long, value_enum)]
        method: MethodArg,

        #[arg(long, value_enum)]
        access: AccessArg,
    },

    /// Membongkar kode CTL_CODE.
    Decode {
        #[arg(value_parser = parse_u32_auto)]
        code: u32,
    },

    /// Melakukan pemeriksaan desain dasar terhadap IOCTL.
    Analyze {
        #[arg(value_parser = parse_u32_auto)]
        code: u32,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum MethodArg {
    Buffered,
    InDirect,
    OutDirect,
    Neither,
}

impl From<MethodArg> for TransferMethod {
    fn from(value: MethodArg) -> Self {
        match value {
            MethodArg::Buffered => Self::Buffered,
            MethodArg::InDirect => Self::InDirect,
            MethodArg::OutDirect => Self::OutDirect,
            MethodArg::Neither => Self::Neither,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum AccessArg {
    Any,
    Read,
    Write,
    ReadWrite,
}

impl From<AccessArg> for Access {
    fn from(value: AccessArg) -> Self {
        match value {
            AccessArg::Any => Self::Any,
            AccessArg::Read => Self::Read,
            AccessArg::Write => Self::Write,
            AccessArg::ReadWrite => Self::ReadWrite,
        }
    }
}

/// Mendukung bilangan desimal dan hexadecimal.
///
/// Contoh:
/// 8192
/// 0x2000
fn parse_u32_auto(value: &str) -> Result<u32, String> {
    let trimmed = value.trim();

    if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16).map_err(|err| format!("Hexadecimal tidak valid: {err}"))
    } else {
        trimmed
            .parse::<u32>()
            .map_err(|err| format!("Angka desimal tidak valid: {err}"))
    }
}

fn print_decoded(code: &IoctlCode) {
    println!();
    println!("========== IOCTL DECODE RESULT ==========");

    println!("Raw Code     : {}", code.to_hex());

    println!(
        "DeviceType   : 0x{:04X} ({})",
        code.device_type(),
        code.device_type()
    );

    println!(
        "Function     : 0x{:03X} ({})",
        code.function(),
        code.function()
    );

    println!("Access       : {}", code.access().as_str());

    println!("Method       : {}", code.method().as_str());

    println!("=========================================");
}

fn print_findings(code: &IoctlCode) {
    println!();
    println!("========== DESIGN ANALYSIS ==========");

    let findings = analyze_ioctl(code);

    for finding in findings {
        println!();
        println!("[{}] {}", finding.severity.as_str(), finding.rule_id);

        println!("Title           : {}", finding.title);
        println!("Description     : {}", finding.description);
        println!("Recommendation  : {}", finding.recommendation);
    }

    println!();
    println!("Legend:");
    println!("INFO    = Informational observation");
    println!("WARNING = Needs design review");
    println!("HIGH    = High-priority review");
    println!();
    println!("Catatan: hasil ini bukan bukti bahwa driver rentan atau aman.");

    println!("=====================================");
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Encode {
            device_type,
            function,
            method,
            access,
        } => {
            let code = IoctlCode::new(device_type, function, access.into(), method.into())?;

            print_decoded(&code);

            println!();
            println!("ENCODED CTL_CODE: {}", code.to_hex());

            print_findings(&code);
        }

        Commands::Decode { code: raw } => {
            let code = IoctlCode::decode(raw);

            print_decoded(&code);
        }

        Commands::Analyze { code: raw } => {
            let code = IoctlCode::decode(raw);

            print_decoded(&code);
            print_findings(&code);
        }
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("ERROR: {error}");
        process::exit(2);
    }
}
