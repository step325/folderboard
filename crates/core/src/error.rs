use std::path::PathBuf;

/// Everything that can go wrong while reading or changing a board.
#[derive(Debug, thiserror::Error)]
pub enum BoardError {
    #[error("no item matches \"{0}\"")]
    NotFound(String),
    #[error("\"{query}\" matches more than one item: {matches}")]
    Ambiguous { query: String, matches: String },
    #[error("text must be a single non-empty line")]
    InvalidText,
    #[error("the board changed in the meantime, reload it")]
    Stale,
    #[error("no BOARD.md here or in any parent folder (create one with: folderboard init)")]
    NoBoard,
    #[error("{0} already exists")]
    Exists(PathBuf),
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
}
