mod common;
use std::path::Path;
use std::time::{Duration, Instant};

use common::run;
use serde_json::Value;

fn widget(dir: &Path, args: &[&str]) -> Value {
    let folder = dir.to_string_lossy();
    let mut all = vec!["widget", args[0], &*folder];
    all.extend(&args[1..]);
    let (ok, out, err) = run(dir, dir, &all, "");
    assert!(ok, "{err}");
    serde_json::from_str(&out).expect("json")
}

#[test]
fn creates_reads_and_toggles_only_the_given_folder() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("BOARD.md"), "# Parent\n").expect("write");
    let d = dir.path().join("it's a \"test\" $HOME");
    std::fs::create_dir(&d).expect("mkdir");
    assert!(widget(&d, &["state"])["board"].is_null(), "the parent's board is not this folder's");
    assert_eq!(widget(&d, &["create"])["board"]["title"], "it's a \"test\" $HOME");
    std::fs::write(d.join("BOARD.md"), "# X\n## Task\n- [ ] A\n").expect("write");
    let done = widget(&d, &["toggle", "2", "A"]);
    assert_eq!((&done["metrics"]["percent"], &done["error"]), (&Value::from(100), &Value::Null));
    let stale = widget(&d, &["toggle", "2", "B"]);
    assert_eq!(stale["error"]["stale"], true);
    assert_eq!(stale["board"]["title"], "X", "the current board comes with the error");
}

#[test]
fn state_waits_for_a_change() {
    let dir = tempfile::tempdir().expect("tempdir");
    let d = dir.path();
    std::fs::write(d.join("BOARD.md"), "# Old\n").expect("write");
    let version = widget(d, &["state"])["version"].as_str().expect("version").to_owned();
    let start = Instant::now();
    std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(400));
            std::fs::write(d.join("BOARD.md"), "# Newer\n").expect("write");
        });
        assert_eq!(widget(d, &["state", &version])["board"]["title"], "Newer");
    });
    assert!(start.elapsed() >= Duration::from_millis(400) && start.elapsed() < Duration::from_secs(20));
}
