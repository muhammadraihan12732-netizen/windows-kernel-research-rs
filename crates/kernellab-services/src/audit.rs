//! In-memory audit trail.
//!
//! Audit entries are intentionally limited to action metadata. They must never
//! contain credentials, tokens, or raw evidence content.

use std::sync::RwLock;

use kernellab_contracts::AuditEvent;

const DEFAULT_LIMIT: usize = 2_000;

pub struct AuditService {
    events: RwLock<Vec<AuditEvent>>,
    limit: usize,
}

impl Default for AuditService {
    fn default() -> Self {
        Self::new(DEFAULT_LIMIT)
    }
}

impl AuditService {
    pub fn new(limit: usize) -> Self {
        Self {
            events: RwLock::new(Vec::new()),
            limit: limit.max(1),
        }
    }

    /// Records an event, keeping the newest entries only.
    pub fn record(
        &self,
        event: impl Into<String>,
        actor: Option<String>,
        detail: Option<String>,
    ) -> AuditEvent {
        let entry = AuditEvent::new(event, actor, detail);
        let mut events = self
            .events
            .write()
            .unwrap_or_else(|error| error.into_inner());
        events.insert(0, entry.clone());
        if events.len() > self.limit {
            events.truncate(self.limit);
        }
        entry
    }

    /// Returns the newest events first.
    pub fn list(&self, limit: usize) -> Vec<AuditEvent> {
        let events = self
            .events
            .read()
            .unwrap_or_else(|error| error.into_inner());
        let take = if limit == 0 {
            events.len()
        } else {
            limit.min(events.len())
        };
        events[..take].to_vec()
    }

    /// Replaces the trail with persisted events ordered newest first.
    pub fn hydrate<I>(&self, events: I)
    where
        I: IntoIterator<Item = AuditEvent>,
    {
        let mut incoming: Vec<AuditEvent> = events.into_iter().collect();
        incoming.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        incoming.truncate(self.limit);
        let mut store = self
            .events
            .write()
            .unwrap_or_else(|error| error.into_inner());
        *store = incoming;
    }

    pub fn len(&self) -> usize {
        self.events
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_events_come_first() {
        let audit = AuditService::new(10);
        audit.record("first", None, None);
        audit.record("second", None, None);

        let events = audit.list(10);

        assert_eq!(events[0].event, "second");
        assert_eq!(events[1].event, "first");
    }

    #[test]
    fn limit_trims_old_entries() {
        let audit = AuditService::new(2);
        audit.record("a", None, None);
        audit.record("b", None, None);
        audit.record("c", None, None);

        assert_eq!(audit.len(), 2);
        assert_eq!(audit.list(10)[0].event, "c");
    }

    #[test]
    fn hydrate_orders_newest_first_and_respects_limit() {
        let audit = AuditService::new(2);
        let mut older = AuditEvent::new("older", None, None);
        older.created_at = chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let mut newer = AuditEvent::new("newer", None, None);
        newer.created_at = chrono::DateTime::parse_from_rfc3339("2026-01-02T00:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let mut newest = AuditEvent::new("newest", None, None);
        newest.created_at = chrono::DateTime::parse_from_rfc3339("2026-01-03T00:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);

        audit.hydrate(vec![older, newer, newest]);

        let events = audit.list(10);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event, "newest");
        assert_eq!(events[1].event, "newer");
    }
}
