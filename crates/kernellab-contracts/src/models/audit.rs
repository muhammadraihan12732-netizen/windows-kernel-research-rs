//! Audit event contract for security-relevant actions.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single audit trail entry.
///
/// Audit detail must never contain passwords, tokens, or raw evidence content.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: Uuid,
    pub event: String,
    pub actor: Option<String>,
    pub detail: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl AuditEvent {
    pub fn new(event: impl Into<String>, actor: Option<String>, detail: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            event: event.into(),
            actor,
            detail,
            created_at: Utc::now(),
        }
    }
}
