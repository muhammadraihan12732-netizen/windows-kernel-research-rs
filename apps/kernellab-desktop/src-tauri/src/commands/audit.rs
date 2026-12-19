//! Audit trail commands.

use kernellab_contracts::AuditEvent;
use kernellab_store::repositories::audit as audit_repo;
use tauri::State;

use crate::errors::CommandError;
use crate::state::AppState;

#[tauri::command]
pub fn list_audit_events(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<AuditEvent>, CommandError> {
    let limit = limit.unwrap_or(100);
    let mut events = state.registry.audit.list(0);

    if let Ok(connection) = state.store.connect() {
        for stored in audit_repo::list(&connection, 0)? {
            if !events.iter().any(|event| event.id == stored.id) {
                events.push(stored);
            }
        }
    }

    events.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.id.to_string().cmp(&left.id.to_string()))
    });
    if limit > 0 && events.len() > limit {
        events.truncate(limit);
    }
    Ok(events)
}
