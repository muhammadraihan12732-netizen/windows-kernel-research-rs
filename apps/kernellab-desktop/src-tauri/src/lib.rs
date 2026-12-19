//! KernelLab desktop shell.
//!
//! The Tauri layer is intentionally thin: it validates command input, calls the
//! shared service registry, emits typed events, and persists snapshots. All
//! analysis logic stays in the existing crates.

mod commands;
mod errors;
mod events;
mod state;

use state::AppState;
use tauri::Manager;

pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .try_init();

    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let state = AppState::new(data_dir).map_err(std::io::Error::other)?;
            app.manage(state);
            tracing::info!("KernelLab desktop state initialized");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::dashboard::dashboard_snapshot,
            commands::ioctl::decode_ioctl,
            commands::ioctl::decode_ioctl_hex,
            commands::ioctl::encode_ioctl,
            commands::ioctl::ioctl_findings,
            commands::ioctl::analyze_ioctl,
            commands::drivers::collect_driver_inventory,
            commands::drivers::import_driver_inventory,
            commands::drivers::get_driver_inventory,
            commands::drivers::get_driver_baseline,
            commands::drivers::get_driver_baseline_diff,
            commands::drivers::save_driver_baseline,
            commands::drivers::load_driver_baseline,
            commands::drivers::export_driver_inventory,
            commands::integrity::enrich_driver_integrity,
            commands::integrity::compare_driver_baseline,
            commands::integrity::analyze_driver_integrity,
            commands::evidence::import_evidence,
            commands::evidence::list_evidence,
            commands::evidence::get_evidence,
            commands::evidence::evidence_count,
            commands::memory::get_memory_result,
            commands::memory::start_memory_analysis,
            commands::findings::list_findings,
            commands::findings::finding_counts,
            commands::findings::update_finding_status,
            commands::reports::generate_report,
            commands::reports::list_reports,
            commands::reports::get_report,
            commands::jobs::list_jobs,
            commands::jobs::get_job,
            commands::jobs::cancel_job,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::settings_path,
            commands::audit::list_audit_events
        ])
        .run(tauri::generate_context!())
        .expect("error while running KernelLab desktop");
}
