use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Folder colours offered by the interface.
pub const COLORS: [&str; 6] = ["manila", "teal", "coral", "violet", "sky", "moss"];

/// Window position and size, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// One widget as saved on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widget {
    pub id: u32,
    pub folder: Option<PathBuf>,
    pub color: String,
    pub bounds: Option<Bounds>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub widgets: Vec<Widget>,
}

impl Config {
    /// Adds an empty widget, using the first colour nobody has yet.
    pub fn add(&mut self) -> Widget {
        let id = self.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        let free = COLORS.iter().find(|c| self.widgets.iter().all(|w| w.color != **c));
        let color = free.unwrap_or(&COLORS[id as usize % COLORS.len()]);
        let widget = Widget { id, folder: None, color: (*color).to_owned(), bounds: None };
        self.widgets.push(widget.clone());
        widget
    }

    /// Reads the settings; a missing file means a first start.
    pub fn read(path: &Path) -> Result<Self, String> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Writes the settings in one step, so a crash cannot leave half a file.
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| fail(&e))?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| fail(&e))?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, bytes).map_err(|e| fail(&e))?;
        std::fs::rename(&tmp, path).map_err(|e| fail(&e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_stay_unique_and_colours_differ() {
        let mut c = Config::default();
        let (a, b) = (c.add(), c.add());
        assert_ne!((a.id, &a.color), (b.id, &b.color));
        c.widgets.retain(|w| w.id != a.id);
        let d = c.add();
        assert_ne!(d.id, b.id);
        assert_eq!(d.color, a.color, "a freed colour is used again");
        (0..10).for_each(|_| drop(c.add()));
    }

    #[test]
    fn settings_survive_a_round_trip_and_reject_garbage() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("new/widgets.json");
        let mut c = Config::read(&path).expect("missing file is a first start");
        c.add();
        c.write(&path).expect("write");
        assert_eq!(Config::read(&path).expect("read"), c);
        std::fs::write(&path, "{").expect("write");
        assert!(Config::read(&path).is_err());
    }
}
