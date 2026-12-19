//! Migrations for the local SQLite database.

use rusqlite::Connection;

use crate::StoreError;

const INIT_SQL: &str = include_str!("../migrations/0001_init.sql");
const SCHEMA_VERSION: i64 = 1;

/// Applies pending migrations using `PRAGMA user_version`.
pub fn migrate(connection: &Connection) -> Result<(), StoreError> {
    let current: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if current > SCHEMA_VERSION {
        return Err(StoreError::Unsupported(format!(
            "database schema version {current} is newer than supported version {SCHEMA_VERSION}"
        )));
    }

    if current < 1 {
        connection.execute_batch(INIT_SQL)?;
    }

    if current < SCHEMA_VERSION {
        connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }

    Ok(())
}
