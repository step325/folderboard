use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::private::{is_mine, open_no_follow, state_dir, OWNER_IS_CHECKED};
use crate::{apply, BoardError, Edit};

/// Name of the board inside a folder.
pub const BOARD_FILE: &str = "BOARD.md";

const LOCK_TIMEOUT: Duration = Duration::from_secs(5);
const SWAP_TIMEOUT: Duration = Duration::from_secs(2);

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> BoardError + '_ {
    move |source| BoardError::Io { path: path.to_owned(), source }
}

/// Finds the board of `dir`, looking up through its parents as far as the home folder.
/// Boards that belong to another user are skipped: in a shared place such as `/tmp`,
/// anyone could leave one for your agent to read.
pub fn find_board(dir: &Path) -> Result<PathBuf, BoardError> {
    let home = std::env::home_dir();
    let mut candidates = search_path(dir, home.as_deref(), OWNER_IS_CHECKED).into_iter().map(|d| d.join(BOARD_FILE));
    let found = candidates.find(|p| p.symlink_metadata().is_ok_and(|m| m.is_file() && is_mine(&m)));
    found.ok_or(BoardError::NoBoard)
}

/// Folders to look in, nearest first. Where file owners are not checked, folders outside
/// the home are trusted only within the repository that contains `dir`.
fn search_path<'a>(dir: &'a Path, home: Option<&Path>, owner_is_checked: bool) -> Vec<&'a Path> {
    let end = |stop: &dyn Fn(&Path) -> bool| dir.ancestors().position(stop).map(|n| n + 1);
    // Resolved first: Windows can spell one folder in several ways, such as `RUNNER~1`.
    let real = |d: &Path| fs::canonicalize(d).ok();
    let home = home.and_then(real);
    let in_home = end(&|d| home.is_some() && real(d) == home);
    let depth = if owner_is_checked {
        in_home.unwrap_or(usize::MAX)
    } else {
        in_home.or_else(|| end(&|d| d.join(".git").exists())).unwrap_or(1)
    };
    dir.ancestors().take(depth).collect()
}

/// Reads a board as text. Links are refused: a repository could point one at a private file.
pub fn read(path: &Path) -> Result<String, BoardError> {
    let mut file = match open_no_follow(path) {
        Ok(file) => file,
        Err(_) if path.is_symlink() => return Err(BoardError::NotRegular(path.to_owned())),
        Err(e) => return Err(io(path)(e)),
    };
    // Checked on the open file, so it cannot be swapped in between.
    if !file.metadata().map_err(io(path))?.is_file() {
        return Err(BoardError::NotRegular(path.to_owned()));
    }
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(io(path))?;
    Ok(text)
}

/// The text of a board with a title and no items.
pub fn empty_board(title: &str) -> String {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("# {title}\n\n## Task\n\n## Me\n\n## Client\n")
}

/// Creates a new board, refusing to replace an existing one.
pub fn create(dir: &Path, content: &str) -> Result<PathBuf, BoardError> {
    let path = dir.join(BOARD_FILE);
    let opened = OpenOptions::new().write(true).create_new(true).open(&path);
    let mut file = match opened {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Err(BoardError::Exists(path)),
        other => other.map_err(io(&path))?,
    };
    file.write_all(content.as_bytes()).map_err(io(&path))?;
    Ok(path)
}

/// Applies `edits` under a lock and swaps the file in one step, so agents working
/// at the same time never lose each other's changes and readers never see half a file.
pub fn update(path: &Path, edits: &[Edit]) -> Result<String, BoardError> {
    // Only the folder is resolved: the board itself must never be reached through a link.
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let path = &fs::canonicalize(dir).map_err(io(dir))?.join(BOARD_FILE);
    let _lock = lock(path)?;
    let before = read(path)?;
    let after = edits.iter().try_fold(before.clone(), |src, edit| apply(&src, edit))?;
    if after != before {
        replace(path, &after)?;
    }
    Ok(after)
}

/// Writes a file in one step, keeping its permissions: readers see the old or the new
/// content, never a mix.
pub fn replace(path: &Path, content: &str) -> Result<(), BoardError> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut tmp = tempfile::Builder::new().prefix(".board-").tempfile_in(dir).map_err(io(path))?;
    tmp.write_all(content.as_bytes()).map_err(io(path))?;
    if let Ok(meta) = fs::metadata(path) {
        tmp.as_file().set_permissions(meta.permissions()).map_err(io(path))?;
    }
    let tmp = tmp.into_temp_path();
    let deadline = Instant::now() + SWAP_TIMEOUT;
    loop {
        // Not `persist`: on Windows it fails while anyone is reading the file, `rename` does
        // not. Antivirus and indexers can still hold it for a moment, hence the retries.
        match fs::rename(&tmp, path) {
            Err(e) if e.kind() == ErrorKind::PermissionDenied && cfg!(windows) && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(10));
            }
            other => return other.map_err(io(path)),
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchecked_owners_limit_the_search_to_home_or_repository() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path().join("shared/repo");
        let deep = repo.join("src/ui");
        fs::create_dir_all(&deep).expect("mkdir");
        let shared = tmp.path().join("shared");
        assert_eq!(search_path(&deep, None, false), [deep.as_path()]);
        assert_eq!(search_path(&deep, Some(&shared), false).last(), Some(&shared.as_path()));
        assert!(search_path(&deep, None, true).contains(&tmp.path()));
        fs::create_dir(repo.join(".git")).expect("mkdir");
        assert_eq!(search_path(&deep, None, false).last(), Some(&repo.as_path()));
    }
}
