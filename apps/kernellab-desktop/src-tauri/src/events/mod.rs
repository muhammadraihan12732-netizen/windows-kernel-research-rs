//! Typed analysis events emitted to the frontend.

pub mod schema;

use kernellab_contracts::AnalysisEvent;
use tauri::{AppHandle, Emitter};

/// Emits an analysis event using its canonical name (`analysis:progress`, ...).
pub fn emit_analysis(app: &AppHandle, event: AnalysisEvent) {
    let name = event.event.as_str();
    if let Err(error) = app.emit(name, &event) {
        tracing::warn!(
            event = name,
            job_id = %event.job_id,
            error = %error,
            "failed to emit analysis event"
        );
    }
}
