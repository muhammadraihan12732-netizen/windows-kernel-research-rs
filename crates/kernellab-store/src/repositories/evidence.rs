//! Evidence metadata persistence.

use kernellab_contracts::EvidenceMetadata;
use rusqlite::{params, Connection, OptionalExtension};

use crate::StoreError;

pub fn upsert(connection: &Connection, evidence: &EvidenceMetadata) -> Result<(), StoreError> {
    let payload = serde_json::to_string(evidence)?;
    let id = evidence.id.to_string();
    // `sha256` is unique. If a row with the same content exists under an older
    // id, remove it first so the canonical record (and payload id) stays unique.
    connection.execute(
        "DELETE FROM evidence WHERE sha256 = ?1 AND id <> ?2",
        params![evidence.sha256, id],
    )?;
    connection.execute(
        "INSERT INTO evidence (id, sha256, case_id, imported_at, payload)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
             sha256 = excluded.sha256,
             case_id = excluded.case_id,
             imported_at = excluded.imported_at,
             payload = excluded.payload",
        params![
            id,
            evidence.sha256,
            evidence.case_id,
            evidence.imported_at.to_rfc3339(),
            payload
        ],
    )?;
    Ok(())
}

pub fn list(connection: &Connection, limit: usize) -> Result<Vec<EvidenceMetadata>, StoreError> {
    let mut statement =
        connection.prepare("SELECT payload FROM evidence ORDER BY imported_at DESC LIMIT ?1")?;
    let rows = statement.query_map(params![limit_value(limit)], |row| row.get::<_, String>(0))?;

    let mut items = Vec::new();
    for row in rows {
        items.push(serde_json::from_str(&row?)?);
    }
    Ok(items)
}

pub fn get(connection: &Connection, id: &str) -> Result<Option<EvidenceMetadata>, StoreError> {
    let payload: Option<String> = connection
        .query_row(
            "SELECT payload FROM evidence WHERE id = ?1",
            params![id],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    match payload {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}

fn limit_value(limit: usize) -> i64 {
    if limit == 0 {
        -1
    } else {
        limit as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn metadata(id: &str, sha256: &str) -> EvidenceMetadata {
        serde_json::from_value(json!({
            "id": id,
            "case_id": "CASE-001",
            "source_file": "synthetic-evidence.json",
            "operating_system": "Windows 11",
            "acquisition_time": null,
            "analysis_tool": "KernelLab",
            "analysis_version": "0.1.0",
            "notes": null,
            "sha256": sha256,
            "size_bytes": 128,
            "imported_at": "2026-12-15T09:00:00Z"
        }))
        .expect("valid evidence metadata fixture")
    }

    fn open_migrated() -> Connection {
        let connection = Connection::open_in_memory().expect("in-memory sqlite");
        crate::migrations::migrate(&connection).expect("migrations apply");
        connection
    }

    #[test]
    fn upsert_resolves_sha256_conflict_to_latest_id() {
        let connection = open_migrated();
        let first = metadata("00000000-0000-4000-8000-000000000001", "abc123");
        let second = metadata("00000000-0000-4000-8000-000000000002", "abc123");

        upsert(&connection, &first).expect("first insert");
        upsert(&connection, &second).expect("conflicting sha256 upsert");

        let stored = list(&connection, 0).expect("list");
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, second.id);
        assert_eq!(stored[0].sha256, "abc123");
    }

    #[test]
    fn upsert_updates_existing_row() {
        let connection = open_migrated();
        let mut item = metadata("00000000-0000-4000-8000-000000000003", "abc123");
        upsert(&connection, &item).expect("insert");
        item.notes = Some("reviewed".to_string());
        upsert(&connection, &item).expect("update");

        let stored = get(&connection, &item.id.to_string())
            .expect("get")
            .expect("row exists");
        assert_eq!(stored.notes.as_deref(), Some("reviewed"));
        assert_eq!(list(&connection, 0).expect("list").len(), 1);
    }
}
