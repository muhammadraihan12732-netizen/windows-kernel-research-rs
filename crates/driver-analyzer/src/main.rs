use clap::{Parser, Subcommand};

use driver_analyzer::{
    analyze_against_baseline, build_report, collect_windows, load_baseline, save_baseline,
    save_report, DriverInventory,
};

use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "driver-analyzer",
    version,
    about = "Windows Driver Inventory & Detection Engine"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Mengambil inventory langsung dari Windows.
    Inventory {
        #[arg(long, default_value = "reports/latest-inventory.json")]
        output: PathBuf,
    },

    /// Membuat baseline dari kondisi Windows saat ini.
    Baseline {
        #[arg(long, default_value = "data/baseline.json")]
        output: PathBuf,
    },

    /// Membandingkan inventory terbaru dengan baseline.
    Scan {
        #[arg(long, default_value = "data/baseline.json")]
        baseline: PathBuf,

        #[arg(long, default_value = "reports/latest-report.json")]
        output: PathBuf,

        #[arg(long, default_value = "reports/latest-inventory.json")]
        inventory_output: PathBuf,
    },

    /// Menjalankan demonstrasi menggunakan data sintetis.
    Demo {
        #[arg(long, default_value = "data/demo-baseline.json")]
        baseline: PathBuf,

        #[arg(long, default_value = "data/demo-current.json")]
        current: PathBuf,

        #[arg(long, default_value = "reports/demo-report.json")]
        output: PathBuf,
    },
}

fn write_inventory(path: &PathBuf, inventory: &DriverInventory) -> Result<(), Box<dyn Error>> {
    save_baseline(path, inventory)?;

    Ok(())
}

fn print_summary(report: &driver_analyzer::AnalysisReport) {
    println!();
    println!("========== ANALYSIS SUMMARY ==========");

    println!("Computer       : {}", report.host.computer_name);

    println!("Operating OS   : {}", report.host.os_caption);

    println!("Driver count   : {}", report.inventory_count);

    println!("Findings       : {}", report.summary.total);

    println!("INFO           : {}", report.summary.info);

    println!("LOW            : {}", report.summary.low);

    println!("MEDIUM         : {}", report.summary.medium);

    println!("HIGH           : {}", report.summary.high);

    println!("======================================");
}

fn run_inventory(output: PathBuf) -> Result<(), Box<dyn Error>> {
    println!("[*] Collecting Windows driver inventory...");

    let inventory = collect_windows()?;

    write_inventory(&output, &inventory)?;

    println!("[+] Inventory collected.");
    println!("[+] Driver count: {}", inventory.driver_count());
    println!("[+] Saved: {}", output.display());

    Ok(())
}

fn run_baseline(output: PathBuf) -> Result<(), Box<dyn Error>> {
    println!("[*] Creating baseline...");

    let inventory = collect_windows()?;

    save_baseline(&output, &inventory)?;

    println!("[+] Baseline created.");
    println!("[+] Driver count: {}", inventory.driver_count());
    println!("[+] Saved: {}", output.display());

    Ok(())
}

fn run_scan(
    baseline_path: PathBuf,
    output: PathBuf,
    inventory_output: PathBuf,
) -> Result<(), Box<dyn Error>> {
    println!("[*] Loading baseline...");

    let baseline = load_baseline(&baseline_path)?;

    println!("[*] Collecting current inventory...");

    let current = collect_windows()?;

    println!("[*] Running detection engine...");

    let findings = analyze_against_baseline(&current, &baseline);

    let report = build_report(&current, Some(&baseline), findings);

    // Simpan inventory lengkap.
    write_inventory(&inventory_output, &current)?;

    // Simpan laporan hasil analisis.
    save_report(&output, &report)?;

    print_summary(&report);

    println!();
    println!("[+] Inventory saved: {}", inventory_output.display());
    println!("[+] Report saved: {}", output.display());

    Ok(())
}

fn run_demo(
    baseline_path: PathBuf,
    current_path: PathBuf,
    output: PathBuf,
) -> Result<(), Box<dyn Error>> {
    println!("[*] Loading synthetic baseline...");

    let baseline = load_baseline(&baseline_path)?;

    println!("[*] Loading synthetic current inventory...");

    let current_bytes = fs::read(&current_path)?;

    let current: DriverInventory = serde_json::from_slice(&current_bytes)?;

    println!("[*] Running detection engine...");

    let findings = analyze_against_baseline(&current, &baseline);

    let report = build_report(&current, Some(&baseline), findings);

    save_report(&output, &report)?;

    print_summary(&report);

    println!();
    println!("[+] DEMO REPORT: {}", output.display());

    Ok(())
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inventory { output } => {
            run_inventory(output)?;
        }

        Commands::Baseline { output } => {
            run_baseline(output)?;
        }

        Commands::Scan {
            baseline,
            output,
            inventory_output,
        } => {
            run_scan(baseline, output, inventory_output)?;
        }

        Commands::Demo {
            baseline,
            current,
            output,
        } => {
            run_demo(baseline, current, output)?;
        }
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!();
        eprintln!("[ERROR] {error}");
        std::process::exit(1);
    }
}
