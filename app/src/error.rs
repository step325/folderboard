use folderboard_core::BoardError;
use serde::{Serialize, Serializer};

/// Errors shown in a widget; `code` lets the interface translate them.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Board(#[from] BoardError),
    #[error("this widget no longer exists")]
    UnknownWidget,
    #[error("no folder selected")]
    NoFolder,
    #[error("unknown colour")]
    BadColor,
    #[error("settings: {0}")]
    Settings(String),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error("{0}")]
    Open(#[from] tauri_plugin_opener::Error),
}

impl AppError {
    fn code(&self) -> &'static str {
        match self {
            Self::Board(BoardError::Stale) => "stale",
            Self::Board(BoardError::NoBoard) => "no_board",
            Self::NoFolder => "no_folder",
            _ => "other",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serde_json::json!({ "code": self.code(), "message": self.to_string() }).serialize(s)
    }
}
