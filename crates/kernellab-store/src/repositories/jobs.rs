//! Job persistence.

use std::collections::BTreeMap;

use kernellab_contracts::{JobRecord, JobState};
use rusqlite::{params, Connection, OptionalExtension};

use crate::StoreError;

pub fn upsert(connection: &Connection, job: &JobRecord) -> Result<(), StoreError> {
    let payload = serde_json::to_string(job)?;
    connection.execute(
        "INSERT INTO jobs (id, kind, state, created_at, payload)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
             state = excluded.state,
             payload = excluded.payload",
        params![
            job.id.to_string(),
            job.kind.as_str(),
            job.state.as_str(),
            job.created_at.to_rfc3339(),
            payload
        ],
    )?;
    Ok(())
}

pub fn get(connection: &Connection, id: &str) -> Result<Option<JobRecord>, StoreError> {
    let payload: Option<String> = connection
        .query_row(
            "SELECT payload FROM jobs WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?;

    match payload {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}

pub fn list(connection: &Connection, limit: usize) -> Result<Vec<JobRecord>, StoreError> {
    let mut statement =
        connection.prepare("SELECT payload FROM jobs ORDER BY created_at DESC LIMIT ?1")?;
    let rows = statement.query_map(params![limit_value(limit)], |row| row.get::<_, String>(0))?;

    let mut jobs = Vec::new();
    for row in rows {
        jobs.push(serde_json::from_str(&row?)?);
    }
    Ok(jobs)
}

fn limit_value(limit: usize) -> i64 {
    if limit == 0 {
        -1
    } else {
        limit as i64
    }
}

pub fn count_by_state(connection: &Connection) -> Result<BTreeMap<String, usize>, StoreError> {
    let mut statement = connection.prepare("SELECT state, COUNT(*) FROM jobs GROUP BY state")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as usize))
    })?;

    let mut counts = BTreeMap::new();
    for row in rows {
        let (state, count) = row?;
        counts.insert(state, count);
    }
    Ok(counts)
}

pub fn count_state(connection: &Connection, state: JobState) -> Result<usize, StoreError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM jobs WHERE state = ?1",
        params![state.as_str()],
        |row| row.get(0),
    )?;
    Ok(count as usize)
}
