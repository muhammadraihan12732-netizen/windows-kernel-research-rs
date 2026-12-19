//! Report persistence.

use kernellab_contracts::ReportRecord;
use rusqlite::{params, Connection};

use crate::StoreError;

pub fn insert(connection: &Connection, report: &ReportRecord) -> Result<(), StoreError> {
    let payload = serde_json::to_string(report)?;
    connection.execute(
        "INSERT INTO reports (id, case_id, format, generated_at, payload)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET payload = excluded.payload",
        params![
            report.id.to_string(),
            report.case_id,
            report.format.as_str(),
            report.generated_at.to_rfc3339(),
            payload
        ],
    )?;
    Ok(())
}

pub fn list(connection: &Connection, limit: usize) -> Result<Vec<ReportRecord>, StoreError> {
    let limit = if limit == 0 { -1 } else { limit as i64 };
    let mut statement =
        connection.prepare("SELECT payload FROM reports ORDER BY generated_at DESC LIMIT ?1")?;
    let rows = statement.query_map(params![limit], |row| row.get::<_, String>(0))?;

    let mut reports = Vec::new();
    for row in rows {
        reports.push(serde_json::from_str(&row?)?);
    }
    Ok(reports)
}

pub fn get(connection: &Connection, id: &str) -> Result<Option<ReportRecord>, StoreError> {
    use rusqlite::OptionalExtension;

    let payload: Option<String> = connection
        .query_row(
            "SELECT payload FROM reports WHERE id = ?1",
            params![id],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    match payload {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}
