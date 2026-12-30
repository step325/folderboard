use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use folderboard_core::{create, find_board, parse, read, update, BoardError, Edit, Role};

#[test]
fn concurrent_writers_lose_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = create(dir.path(), "# X\n").expect("create");
    let writing = AtomicBool::new(true);
    thread::scope(|s| {
        // A widget reading all the time must neither block writers nor see half a file.
        s.spawn(|| {
            while writing.load(Ordering::Relaxed) {
                assert!(read(&path).expect("read").starts_with("# X\n"));
            }
        });
        let mut writers = Vec::new();
        for t in 0..8 {
            let path = &path;
            writers.push(s.spawn(move || {
                for n in 0..10 {
                    let add = Edit::Add { role: Role::Task, text: format!("t{t}-{n}"), due: None };
                    update(path, &[add]).expect("update");
                }
            }));
        }
        let results: Vec<_> = writers.into_iter().map(|w| w.join()).collect();
        writing.store(false, Ordering::Relaxed);
        assert!(results.iter().all(Result::is_ok));
    });
    let board = parse(&read(&path).expect("read"));
    assert_eq!(board.sections[0].items.len(), 80);
    let files = std::fs::read_dir(dir.path()).expect("dir").count();
    assert_eq!(files, 1, "no temp or lock files left behind");
}

#[test]
fn failed_batch_changes_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = create(dir.path(), "# X\n## Me\n- [ ] A\n").expect("create");
    let edits = [Edit::Remove("A".into()), Edit::Remove("missing".into())];
    assert!(update(&path, &edits).is_err());
    assert_eq!(read(&path).expect("read"), "# X\n## Me\n- [ ] A\n");
}

#[test]
fn finds_board_in_parents_and_never_overwrites() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = create(dir.path(), "# X\n").expect("create");
    let deep = dir.path().join("a/b");
    std::fs::create_dir_all(&deep).expect("mkdir");
    assert_eq!(find_board(&deep).expect("found"), path);
    assert!(matches!(create(dir.path(), ""), Err(BoardError::Exists(_))));
}

#[cfg(unix)]
#[test]
fn a_linked_board_is_never_read_or_written() {
    let dir = tempfile::tempdir().expect("tempdir");
    let secret = dir.path().join("secret.txt");
    std::fs::write(&secret, "- [ ] private\n").expect("write");
    let repo = dir.path().join("repo");
    std::fs::create_dir(&repo).expect("mkdir");
    let link = repo.join("BOARD.md");
    std::os::unix::fs::symlink(&secret, &link).expect("symlink");
    assert!(matches!(find_board(&repo), Err(BoardError::NoBoard)));
    assert!(matches!(read(&link), Err(BoardError::NotRegular(_))));
    assert!(matches!(update(&link, &[Edit::Remove("private".into())]), Err(BoardError::NotRegular(_))));
    assert_eq!(std::fs::read_to_string(&secret).expect("read"), "- [ ] private\n");
}

#[cfg(unix)]
#[test]
fn the_state_folder_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let mode = folderboard_core::state_dir().expect("dir").metadata().expect("meta").permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
}
