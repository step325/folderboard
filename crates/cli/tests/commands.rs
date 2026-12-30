mod common;
use common::run;

#[test]
fn full_cycle_from_init_to_prune() {
    let dir = tempfile::tempdir().expect("tempdir");
    let d = dir.path();
    let go = |args: &[&str]| {
        let (ok, out, err) = run(d, d, args, "");
        assert!(ok, "{args:?}: {err}");
        out
    };
    go(&["init", "Harbour Café"]);
    go(&["add", "task", "Payments", "@2099-01-10"]);
    go(&["add", "task", "Menu"]);
    go(&["add", "client", "Ask for photos"]);
    go(&["set", "payments", "60%"]);
    go(&["set", "menu", "blocked"]);
    go(&["recap", "Almost there"]);
    let shown = go(&["show"]);
    assert!(shown.starts_with("# Harbour Café (30%"), "{shown}");
    assert!(shown.contains("> Almost there"));
    assert!(shown.contains("[/] Payments 60% @2099-01-10"));
    go(&["done", "menu"]);
    go(&["due", "payments", "none"]);
    go(&["set", "payments", "100%"]);
    go(&["prune"]);
    let file = std::fs::read_to_string(d.join("BOARD.md")).expect("board");
    assert!(file.contains("done: 2") && !file.contains("Payments"));
    go(&["rm", "photos"]);
    let json: serde_json::Value = serde_json::from_str(&go(&["show", "--json"])).expect("json");
    assert_eq!(json["metrics"]["percent"], 100);
}

#[test]
fn errors_are_reported_without_changes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let d = dir.path();
    let (ok, _, err) = run(d, d, &["show"], "");
    assert!(!ok && err.contains("folderboard init"));
    std::fs::write(d.join("BOARD.md"), "# X\n## Task\n- [ ] Pay A\n- [ ] Pay B\n").expect("write");
    let (ok, _, err) = run(d, d, &["done", "pay"], "");
    assert!(!ok && err.contains("Pay A; Pay B"));
    let (ok, _, err) = run(d, d, &["set", "pay a", "140%"], "");
    assert!(!ok && err.contains("140%"));
    let (ok, _, _) = run(d, d, &["add", "task", "X", "@2027-02-30"], "");
    assert!(!ok);
}

#[test]
fn control_characters_never_reach_the_terminal() {
    let dir = tempfile::tempdir().expect("tempdir");
    let d = dir.path();
    let board = "# X\u{1b}]0;own\u{7}\n## Task\n- [ ] Pay \u{1b}[2J A\n- [ ] Pay \u{9b}31m B\n";
    std::fs::write(d.join("BOARD.md"), board).expect("write");
    let (_, out, _) = run(d, d, &["show"], "");
    let (_, json, _) = run(d, d, &["show", "--json"], "");
    let (_, _, err) = run(d, d, &["done", "pay"], "");
    for text in [out, json, err] {
        assert!(text.contains("Pay"), "{text:?}");
        assert!(!text.chars().any(|c| c.is_control() && c != '\n'), "{text:?}");
    }
}
