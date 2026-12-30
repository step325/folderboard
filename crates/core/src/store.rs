use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{apply, BoardError, Edit};

/// Name of the board inside a folder.
pub const BOARD_FILE: &str = "BOARD.md";

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> BoardError + '_ {
    move |source| BoardError::Io { path: path.to_owned(), source }
}

/// Finds the board of `dir`, looking up through its parents.
pub fn find_board(dir: &Path) -> Result<PathBuf, BoardError> {
    let found = dir.ancestors().map(|d| d.join(BOARD_FILE)).find(|p| p.is_file());
    found.ok_or(BoardError::NoBoard)
}

/// Reads a board as text.
pub fn read(path: &Path) -> Result<String, BoardError> {
    fs::read_to_string(path).map_err(io(path))
}

/// Creates a new board, refusing to replace an existing one.
pub fn create(dir: &Path, content: &str) -> Result<PathBuf, BoardError> {
    let path = dir.join(BOARD_FILE);
    let opened = OpenOptions::new().write(true).create_new(true).open(&path);
    let mut file = match opened {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Err(BoardError::Exists(path)),
        other => other.map_err(io(&path))?,
    };
    file.write_all(content.as_bytes()).map_err(io(&path))?;
    Ok(path)
}

/// Applies `edits` under a lock and swaps the file in one step, so agents working
/// at the same time never lose each other's changes and readers never see half a file.
pub fn update(path: &Path, edits: &[Edit]) -> Result<String, BoardError> {
    let path = &fs::canonicalize(path).map_err(io(path))?;
    let _lock = lock(path)?;
    let before = read(path)?;
    let after = edits.iter().try_fold(before.clone(), |src, edit| apply(&src, edit))?;
    if after != before {
        replace(path, &after)?;
    }
    Ok(after)
}

fn replace(path: &Path, content: &str) -> Result<(), BoardError> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut tmp = tempfile::Builder::new().prefix(".board-").tempfile_in(dir).map_err(io(path))?;
    tmp.write_all(content.as_bytes()).map_err(io(path))?;
    let permissions = fs::metadata(path).map_err(io(path))?.permissions();
    tmp.as_file().set_permissions(permissions).map_err(io(path))?;
    tmp.persist(path).map_err(|e| BoardError::Io { path: path.to_owned(), source: e.error })?;
    Ok(())
}

/// The lock lives in the temp folder: sandboxed agents can write there, and the
/// project folder stays clean.
fn lock(path: &Path) -> Result<File, BoardError> {
    let name = format!("folderboard-{:016x}.lock", fnv1a(path.as_os_str().as_encoded_bytes()));
    let lock_path = std::env::temp_dir().join(name);
    let mut options = OpenOptions::new();
    let file = options.create(true).truncate(false).write(true).open(&lock_path).map_err(io(&lock_path))?;
    file.lock().map_err(io(&lock_path))?;
    Ok(file)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}
