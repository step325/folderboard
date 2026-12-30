use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::private::{is_mine, state_dir};
use crate::{apply, BoardError, Edit};

/// Name of the board inside a folder.
pub const BOARD_FILE: &str = "BOARD.md";

const LOCK_TIMEOUT: Duration = Duration::from_secs(5);

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> BoardError + '_ {
    move |source| BoardError::Io { path: path.to_owned(), source }
}

/// Finds the board of `dir`, looking up through its parents as far as the home folder.
/// Boards that belong to another user are skipped: in a shared place such as `/tmp`,
/// anyone could leave one for your agent to read.
pub fn find_board(dir: &Path) -> Result<PathBuf, BoardError> {
    let home = std::env::home_dir();
    for folder in dir.ancestors() {
        let path = folder.join(BOARD_FILE);
        if path.symlink_metadata().is_ok_and(|m| m.is_file() && is_mine(&m)) {
            return Ok(path);
        }
        if home.as_deref() == Some(folder) {
            break;
        }
    }
    Err(BoardError::NoBoard)
}

/// Reads a board as text. Links are refused: a repository could point one at a private file.
pub fn read(path: &Path) -> Result<String, BoardError> {
    if !path.symlink_metadata().map_err(io(path))?.is_file() {
        return Err(BoardError::NotRegular(path.to_owned()));
    }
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
    read(path)?;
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

/// Locks live outside the project, so its folder stays clean.
fn lock(path: &Path) -> Result<File, BoardError> {
    let name = format!("{:016x}.lock", fnv1a(path.as_os_str().as_encoded_bytes()));
    let lock_path = state_dir()?.join(name);
    let mut options = OpenOptions::new();
    let file = options.create(true).truncate(false).write(true).open(&lock_path).map_err(io(&lock_path))?;
    let deadline = Instant::now() + LOCK_TIMEOUT;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::Error(e)) => return Err(io(&lock_path)(e)),
            Err(TryLockError::WouldBlock) if Instant::now() >= deadline => return Err(BoardError::Busy),
            Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(5)),
        }
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}
