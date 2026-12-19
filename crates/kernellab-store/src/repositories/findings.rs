//! Finding persistence.

use kernellab_contracts::{FindingRecord, FindingStatus, SeverityCounts};
use rusqlite::{params, Connection, OptionalExtension};

use crate::StoreError;

pub fn upsert(connection: &Connection, finding: &FindingRecord) -> Result<(), StoreError> {
    let payload = serde_json::to_string(finding)?;
    connection.execute(
        "INSERT INTO findings (id, job_id, rule_id, severity, source, status, created_at, payload)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(id) DO UPDATE SET
             status = excluded.status,
             payload = excluded.payload",
        params![
            finding.id.to_string(),
            finding.job_id.map(|id| id.to_string()),
            finding.rule_id,
            finding.severity.as_str(),
            finding.source.as_str(),
            finding.status.as_str(),
            finding.created_at.to_rfc3339(),
            payload
        ],
    )?;
    Ok(())
}

pub fn upsert_many(
    connection: &mut Connection,
    findings: &[FindingRecord],
) -> Result<(), StoreError> {
    let transaction = connection.transaction()?;
    for finding in findings {
        upsert(&transaction, finding)?;
    }
    transaction.commit()?;
    Ok(())
}

/// Atomically replaces every persisted finding for one source module.
pub fn replace_for_source(
    connection: &mut Connection,
    source: &str,
    findings: &[FindingRecord],
) -> Result<(), StoreError> {
    let transaction = connection.transaction()?;
    transaction.execute("DELETE FROM findings WHERE source = ?1", params![source])?;
    for finding in findings {
        upsert(&transaction, finding)?;
    }
    transaction.commit()?;
    Ok(())
}

pub fn list(connection: &Connection, limit: usize) -> Result<Vec<FindingRecord>, StoreError> {
    let mut statement =
        connection.prepare("SELECT payload FROM findings ORDER BY created_at DESC LIMIT ?1")?;
    let rows = statement.query_map(params![limit_value(limit)], |row| row.get::<_, String>(0))?;

    let mut findings = Vec::new();
    for row in rows {
        findings.push(serde_json::from_str(&row?)?);
    }
    Ok(findings)
}

pub fn update_status(
    connection: &Connection,
    id: &str,
    status: FindingStatus,
) -> Result<Option<FindingRecord>, StoreError> {
    let payload: Option<String> = connection
        .query_row(
            "SELECT payload FROM findings WHERE id = ?1",
            params![id],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    let Some(payload) = payload else {
        return Ok(None);
    };

    let mut finding: FindingRecord = serde_json::from_str(&payload)?;
    finding.status = status;
    upsert(connection, &finding)?;
    Ok(Some(finding))
}

pub fn counts(connection: &Connection) -> Result<SeverityCounts, StoreError> {
    let findings = list(connection, 0)?;
    Ok(SeverityCounts::from_findings(&findings))
}

fn limit_value(limit: usize) -> i64 {
    if limit == 0 {
        -1
    } else {
        limit as i64
    }
}
