//! Settings persistence.

use kernellab_contracts::AppSettings;
use rusqlite::{params, Connection, OptionalExtension};

use crate::StoreError;

const SETTINGS_KEY: &str = "app";

pub fn save(connection: &Connection, settings: &AppSettings) -> Result<(), StoreError> {
    let payload = serde_json::to_string(settings)?;
    connection.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![SETTINGS_KEY, payload],
    )?;
    Ok(())
}

pub fn load(connection: &Connection) -> Result<Option<AppSettings>, StoreError> {
    let payload: Option<String> = connection
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![SETTINGS_KEY],
            |row| row.get(0),
        )
        .optional()?;

    match payload {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}
