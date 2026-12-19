use clap::{Parser, Subcommand};
use module_04_driver_integrity::{
    analyze_integrity_with_config, build_report, collect_windows, enrich_inventory,
    load_integrity_baseline, save_integrity_baseline, save_report, AnalyzerConfig,
};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "module-04-driver-integrity",
    version,
    about = "Windows driver image integrity analyzer"
)]
struct Cli {
    #[arg(
        long,
        default_value = "crates/module-04-driver-integrity/config/analyzer.json"
    )]
    config: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Collect and save the current driver inventory with integrity metadata.
    #[command(alias = "inspect")]
    Inventory {
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Collect the current inventory and save it as the trusted baseline.
    Baseline {
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Compare a fresh inventory to the saved baseline.
    Scan {
        #[arg(long)]
        baseline: Option<PathBuf>,
        #[arg(long)]
        inventory_output: Option<PathBuf>,
        #[arg(long)]
        report_output: Option<PathBuf>,
    },
}

fn load_config(path: &PathBuf) -> Result<AnalyzerConfig, Box<dyn Error>> {
    let bytes = fs::read(path)?;
    let config: AnalyzerConfig = serde_json::from_slice(&bytes)?;
    if config.schema_version != 1 {
        return Err(format!(
            "Unsupported analyzer config schema: {}",
            config.schema_version
        )
        .into());
    }
    if !config.hash_algorithm.eq_ignore_ascii_case("SHA-256")
        && !config.hash_algorithm.eq_ignore_ascii_case("SHA256")
    {
        return Err(format!("Unsupported hash algorithm: {}", config.hash_algorithm).into());
    }
    if config.verify_signatures
        && !config
            .signature_provider
            .eq_ignore_ascii_case("Windows Authenticode")
    {
        return Err(format!(
            "Unsupported signature provider: {}",
            config.signature_provider
        )
        .into());
    }
    Ok(config)
}

fn collect_enriched(
    config: &AnalyzerConfig,
) -> Result<driver_analyzer::DriverInventory, Box<dyn Error>> {
    let mut inventory = collect_windows()?;
    enrich_inventory(&mut inventory, config.verify_signatures)?;
    Ok(inventory)
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let config = load_config(&cli.config)?;

    match cli.command {
        Commands::Inventory { output } => {
            let inventory = collect_enriched(&config)?;
            let path = output.unwrap_or_else(|| PathBuf::from(&config.inventory_path));
            save_integrity_baseline(&path, &inventory)?;
            println!(
                "Collected {} drivers; inventory saved to {}",
                inventory.driver_count(),
                path.display()
            );
        }
        Commands::Baseline { output } => {
            let inventory = collect_enriched(&config)?;
            let path = output.unwrap_or_else(|| PathBuf::from(&config.baseline_path));
            save_integrity_baseline(&path, &inventory)?;
            println!(
                "Baseline created for {} drivers at {}",
                inventory.driver_count(),
                path.display()
            );
        }
        Commands::Scan {
            baseline,
            inventory_output,
            report_output,
        } => {
            let baseline_path = baseline.unwrap_or_else(|| PathBuf::from(&config.baseline_path));
            let baseline_inventory = load_integrity_baseline(&baseline_path)?;
            let inventory = collect_enriched(&config)?;
            let findings =
                analyze_integrity_with_config(&inventory, &baseline_inventory, &config.detection);
            let report = build_report(inventory.clone(), findings);

            let inventory_path =
                inventory_output.unwrap_or_else(|| PathBuf::from(&config.inventory_path));
            let report_path = report_output.unwrap_or_else(|| PathBuf::from(&config.report_path));

            save_integrity_baseline(&inventory_path, &inventory)?;
            save_report(&report_path, &report)?;
            println!(
                "Scanned {} drivers; {} findings. Report saved to {}",
                report.inventory.drivers.len(),
                report.summary.total,
                report_path.display()
            );
        }
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("ERROR: {error}");
        std::process::exit(1);
    }
}
