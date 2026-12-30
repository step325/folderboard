use std::fs::{self, Metadata};
use std::path::PathBuf;

use crate::BoardError;

/// Folder for locks and session notes, readable by the current user only. It sits in the
/// temp folder because sandboxed agents can write there but not in the home folder.
pub fn state_dir() -> Result<PathBuf, BoardError> {
    let dir = std::env::temp_dir().join(dir_name());
    let made = create_private(&dir);
    match made {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(BoardError::Io { path: dir, source: e }),
        _ => {}
    }
    // Someone else may have created it first, or left a link in its place.
    let safe = fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir() && is_mine(&m) && is_private(&m));
    if safe {
        Ok(dir)
    } else {
        Err(BoardError::UnsafeStateDir(dir))
    }
}

#[cfg(unix)]
mod os {
    use super::{fs, Metadata};
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};

    pub fn dir_name() -> String {
        format!("folderboard-{}", rustix::process::geteuid().as_raw())
    }

    pub fn create_private(dir: &std::path::Path) -> std::io::Result<()> {
        fs::DirBuilder::new().mode(0o700).create(dir)
    }

    pub fn is_mine(meta: &Metadata) -> bool {
        meta.uid() == rustix::process::geteuid().as_raw()
    }

    pub fn is_private(meta: &Metadata) -> bool {
        meta.mode() & 0o077 == 0
    }
}

/// On Windows the temp folder already belongs to one user.
#[cfg(not(unix))]
mod os {
    use super::{fs, Metadata};

    pub fn dir_name() -> String {
        "folderboard".into()
    }

    pub fn create_private(dir: &std::path::Path) -> std::io::Result<()> {
        fs::create_dir(dir)
    }

    pub fn is_mine(_: &Metadata) -> bool {
        true
    }

    pub fn is_private(_: &Metadata) -> bool {
        true
    }
}

pub(crate) use os::is_mine;
use os::{create_private, dir_name, is_private};
