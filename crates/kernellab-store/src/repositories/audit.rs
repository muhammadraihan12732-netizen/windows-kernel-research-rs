//! Audit event persistence.

use kernellab_contracts::AuditEvent;
use rusqlite::{params, Connection};

use crate::StoreError;

pub fn insert(connection: &Connection, event: &AuditEvent) -> Result<(), StoreError> {
    let payload = serde_json::to_string(event)?;
    connection.execute(
        "INSERT INTO audit_events (id, event, created_at, payload)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO NOTHING",
        params![
            event.id.to_string(),
            event.event,
            event.created_at.to_rfc3339(),
            payload
        ],
    )?;
    Ok(())
}

pub fn list(connection: &Connection, limit: usize) -> Result<Vec<AuditEvent>, StoreError> {
    let limit = if limit == 0 { -1 } else { limit as i64 };
    let mut statement =
        connection.prepare("SELECT payload FROM audit_events ORDER BY created_at DESC LIMIT ?1")?;
    let rows = statement.query_map(params![limit], |row| row.get::<_, String>(0))?;

    let mut events = Vec::new();
    for row in rows {
        events.push(serde_json::from_str(&row?)?);
    }
    Ok(events)
}
