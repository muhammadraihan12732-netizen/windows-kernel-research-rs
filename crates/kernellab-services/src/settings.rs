//! Settings service with optional JSON persistence.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use kernellab_contracts::{AppError, AppSettings};

pub struct SettingsService {
    settings: RwLock<AppSettings>,
    path: Option<PathBuf>,
}

impl SettingsService {
    /// Loads settings from `path` when present, falling back to defaults.
    pub fn new(path: Option<PathBuf>) -> Self {
        let settings = path
            .as_deref()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<AppSettings>(&bytes).ok())
            .unwrap_or_default();

        Self {
            settings: RwLock::new(settings),
            path,
        }
    }

    pub fn get(&self) -> AppSettings {
        self.settings
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn update(&self, settings: AppSettings) -> Result<AppSettings, AppError> {
        settings
            .validate()
            .map_err(|message| AppError::InvalidInput(message))?;

        if let Some(path) = self.path.as_deref() {
            persist(path, &settings)?;
        }

        let mut current = self
            .settings
            .write()
            .unwrap_or_else(|error| error.into_inner());
        *current = settings.clone();
        Ok(settings)
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
}

fn persist(path: &Path, settings: &AppSettings) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(AppError::Io)?;
        }
    }

    let json = serde_json::to_vec_pretty(settings)?;
    fs::write(path, json).map_err(AppError::Io)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_used_without_a_file() {
        let service = SettingsService::new(None);
        assert!(service.get().read_only);
    }

    #[test]
    fn rejects_invalid_update() {
        let service = SettingsService::new(None);
        let mut settings = AppSettings::default();
        settings.read_only = false;

        assert!(service.update(settings).is_err());
        assert!(service.get().read_only);
    }

    #[test]
    fn persists_and_reloads_settings() {
        let path =
            std::env::temp_dir().join(format!("kernellab-settings-{}.json", uuid::Uuid::new_v4()));
        let service = SettingsService::new(Some(path.clone()));
        let mut settings = AppSettings::default();
        settings.log_level = "debug".into();
        service.update(settings).unwrap();

        let reloaded = SettingsService::new(Some(path.clone()));
        assert_eq!(reloaded.get().log_level, "debug");

        let _ = fs::remove_file(path);
    }
}
