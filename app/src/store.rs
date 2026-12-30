use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::config::{Config, Widget};
use crate::error::AppError;

/// Shared settings; every change through `update` is written to disk.
pub struct Store {
    path: PathBuf,
    config: Mutex<Config>,
}

impl Store {
    pub fn load(dir: PathBuf) -> Result<Self, AppError> {
        let path = dir.join("widgets.json");
        let config = Config::read(&path).map_err(AppError::Settings)?;
        Ok(Self { path, config: Mutex::new(config) })
    }

    fn lock(&self) -> MutexGuard<'_, Config> {
        self.config.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn widgets(&self) -> Vec<Widget> {
        self.lock().widgets.clone()
    }

    pub fn get(&self, id: u32) -> Result<Widget, AppError> {
        self.lock().widgets.iter().find(|w| w.id == id).cloned().ok_or(AppError::UnknownWidget)
    }

    pub fn update<T>(&self, change: impl FnOnce(&mut Config) -> T) -> Result<T, AppError> {
        let mut config = self.lock();
        let before = config.clone();
        let out = change(&mut config);
        if *config != before {
            config.write(&self.path).map_err(AppError::Settings)?;
        }
        Ok(out)
    }

    /// Changes one widget.
    pub fn edit(&self, id: u32, change: impl FnOnce(&mut Widget)) -> Result<(), AppError> {
        self.update(|c| c.widgets.iter_mut().find(|w| w.id == id).map(change))?.ok_or(AppError::UnknownWidget)
    }

    pub fn save_or_report(&self) {
        if let Err(e) = self.lock().write(&self.path) {
            eprintln!("folderboard: {e}");
        }
    }
}
