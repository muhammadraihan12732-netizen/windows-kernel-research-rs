use anyhow::Result;
use clap::{Parser, Subcommand};
use module_05_memory_forensics::analysis::{
    AnalysisProgress, AnalysisRequest, AnalysisService, StageStatus,
};
use module_05_memory_forensics::{importer, normalizer, scoring};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "memory-forensics",
    version,
    about = "Offline Windows memory forensics engine"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate and summarize normalized forensic evidence.
    Validate {
        #[arg(long)]
        evidence: PathBuf,
    },
    /// Analyze evidence and optionally correlate a driver inventory.
    Analyze {
        #[arg(long)]
        evidence: PathBuf,
        #[arg(long)]
        inventory: Option<PathBuf>,
        #[arg(long, default_value = "reports/forensic-report.json")]
        output: PathBuf,
    },
}

fn run() -> Result<()> {
    match Cli::parse().command {
        Commands::Validate { evidence } => {
            let mut data = importer::load_evidence(&evidence)?;
            normalizer::normalize_evidence(&mut data);
            println!("Evidence JSON valid.");
            println!("Case ID: {}", data.metadata.case_id);
            println!("Processes: {}", data.processes.len());
            println!("Scanned processes: {}", data.scanned_processes.len());
            println!("Drivers: {}", data.drivers.len());
            println!("Kernel modules: {}", data.kernel_modules.len());
            println!("Network connections: {}", data.network_connections.len());
        }
        Commands::Analyze {
            evidence,
            inventory,
            output,
        } => {
            run_analysis(evidence, inventory, output)?;
        }
    }
    Ok(())
}

fn run_analysis(
    evidence_path: PathBuf,
    inventory_path: Option<PathBuf>,
    output_path: PathBuf,
) -> Result<()> {
    let request = AnalysisRequest {
        evidence_path,
        inventory_path,
        output_path: Some(output_path.clone()),
    };
    let result = AnalysisService.analyze(&request, |progress: AnalysisProgress| {
        if progress.status == StageStatus::Started {
            println!(
                "[{}/{}] {}",
                progress.step,
                progress.total_steps,
                progress.stage.label()
            );
        }
    })?;
    let final_report = result.report;

    println!();
    println!("========== ANALYSIS RESULT ==========");
    println!("Case ID       : {}", final_report.case_id);
    println!(
        "Processes     : {}",
        final_report.evidence_summary.process_count
    );
    println!(
        "Drivers       : {}",
        final_report.evidence_summary.driver_count
    );
    println!(
        "Kernel modules: {}",
        final_report.evidence_summary.kernel_module_count
    );
    println!(
        "Findings      : {}",
        final_report.evidence_summary.finding_count
    );
    println!("Score         : {}", final_report.overall_score);
    println!(
        "Priority      : {}",
        scoring::score_interpretation(final_report.overall_score)
    );
    println!("Report        : {}", output_path.display());
    println!("=====================================");
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("ERROR: {error:#}");
        std::process::exit(1);
    }
}
