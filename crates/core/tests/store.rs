use std::thread;

use folderboard_core::{create, find_board, parse, read, update, BoardError, Edit, Role};

#[test]
fn concurrent_writers_lose_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = create(dir.path(), "# X\n").expect("create");
    thread::scope(|s| {
        for t in 0..8 {
            let path = &path;
            s.spawn(move || {
                for n in 0..10 {
                    let add = Edit::Add { role: Role::Task, text: format!("t{t}-{n}"), due: None };
                    update(path, &[add]).expect("update");
                }
            });
        }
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
