//! Local SQLite persistence for the KernelLab desktop platform.
//!
//! Only serializable contracts are stored. Repositories keep a JSON `payload`
//! column plus indexed columns for ordering and filtering, so migrations and
//! the Rust models stay in sync.

pub mod db;
pub mod migrations;
pub mod repositories;

pub use db::Database;

use thiserror::Error;

/// Storage-layer error.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("unsupported database state: {0}")]
    Unsupported(String),
}
