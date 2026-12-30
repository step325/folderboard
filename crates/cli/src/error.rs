use std::path::PathBuf;

use folderboard_core::BoardError;

#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error(transparent)]
    Board(#[from] BoardError),
    #[error("\"{0}\" is not a state: use a percentage (0-100%), todo, doing, blocked or done")]
    BadState(String),
    #[error("\"{0}\" is not a date: use YYYY-MM-DD")]
    BadDate(String),
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{path} is not plain JSON, so it was left untouched: {source}")]
    Settings { path: PathBuf, source: serde_json::Error },
    #[error("{0} has an unexpected structure, so it was left untouched")]
    Structure(PathBuf),
    #[error("home folder not found")]
    NoHome,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("output: {0}")]
    Output(#[from] std::io::Error),
}
