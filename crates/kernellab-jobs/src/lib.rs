//! Asynchronous, cancellation-aware analysis job engine.

pub mod cancel;
pub mod engine;

pub use cancel::CancellationFlag;
pub use engine::JobEngine;
