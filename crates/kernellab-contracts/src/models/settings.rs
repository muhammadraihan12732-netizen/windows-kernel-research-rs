//! Application settings contract.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// User-editable application settings.
///
/// Defaults are defensive: read-only analysis, signature verification enabled,
/// and a conservative evidence size limit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: Theme,
    pub log_level: String,
    pub max_evidence_bytes: u64,
    pub verify_signatures: bool,
    pub read_only: bool,
    pub database_path: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            log_level: "info".to_string(),
            max_evidence_bytes: 256 * 1024 * 1024,
            verify_signatures: true,
            read_only: true,
            database_path: "kernellab.sqlite".to_string(),
        }
    }
}

impl AppSettings {
    /// Validates user-supplied settings before persisting them.
    pub fn validate(&self) -> Result<(), String> {
        const LOG_LEVELS: [&str; 5] = ["trace", "debug", "info", "warn", "error"];

        if !LOG_LEVELS.contains(&self.log_level.as_str()) {
            return Err(format!("unsupported log level: {}", self.log_level));
        }
        if self.max_evidence_bytes == 0 {
            return Err("max_evidence_bytes must be greater than zero".to_string());
        }
        if self.database_path.trim().is_empty() {
            return Err("database_path must not be empty".to_string());
        }
        if !self.read_only {
            return Err("this build only supports read-only analysis".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_read_only() {
        let settings = AppSettings::default();
        assert!(settings.read_only);
        assert!(settings.verify_signatures);
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn rejects_unknown_log_level() {
        let mut settings = AppSettings::default();
        settings.log_level = "verbose".into();
        assert!(settings.validate().is_err());
    }

    #[test]
    fn rejects_non_read_only_mode() {
        let mut settings = AppSettings::default();
        settings.read_only = false;
        assert!(settings.validate().is_err());
    }
}
