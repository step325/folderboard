mod common;
use std::fs;

use common::run;

const SETTINGS: &str =
    r#"{"model":"opus","hooks":{"Stop":[{"hooks":[{"type":"command","command":"mine"}]}]},"env":{"A":"1"}}"#;

#[test]
fn previews_by_default_then_installs_and_uninstalls_cleanly() {
    let home = tempfile::tempdir().expect("tempdir");
    let h = home.path();
    fs::create_dir_all(h.join(".claude")).expect("mkdir");
    fs::create_dir_all(h.join(".codex")).expect("mkdir");
    let settings = h.join(".claude/settings.json");
    fs::write(&settings, SETTINGS).expect("write");

    let (ok, out, _) = run(h, h, &["install"], "");
    assert!(ok && out.contains("--yes"));
    assert_eq!(fs::read_to_string(&settings).expect("read"), SETTINGS);

    for _ in 0..2 {
        assert!(run(h, h, &["install", "--yes"], "").0);
    }
    let text = fs::read_to_string(&settings).expect("read");
    let json: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(json["hooks"]["Stop"].as_array().map(Vec::len), Some(2), "no duplicates");
    assert_eq!(json["hooks"]["Stop"][0]["hooks"][0]["command"], "mine");
    assert_eq!(json["env"]["A"], "1");
    assert!(text.find("model") < text.find("env"), "key order kept");
    assert!(h.join(".claude/skills/folderboard/SKILL.md").is_file());
    assert!(h.join(".codex/hooks.json").is_file());
    assert!(h.join(".agents/skills/folderboard/SKILL.md").is_file());
    assert!(!h.join(".config/opencode").exists(), "agents that are absent stay untouched");

    assert!(run(h, h, &["uninstall", "--yes"], "").0);
    let after: serde_json::Value = serde_json::from_str(&fs::read_to_string(&settings).expect("read")).expect("json");
    let before: serde_json::Value = serde_json::from_str(SETTINGS).expect("json");
    assert_eq!(after, before);
    assert!(!h.join(".claude/skills").exists());
    assert!(!h.join(".agents").exists());
    assert!(h.join(".claude").is_dir() && h.join(".codex").is_dir());
}

#[test]
fn refuses_to_touch_settings_it_cannot_read() {
    let home = tempfile::tempdir().expect("tempdir");
    let h = home.path();
    fs::create_dir_all(h.join(".claude")).expect("mkdir");
    fs::write(h.join(".claude/settings.json"), "{ // comment\n}").expect("write");
    let (ok, _, err) = run(h, h, &["install", "--yes"], "");
    assert!(!ok && err.contains("settings.json"));
    assert_eq!(fs::read_to_string(h.join(".claude/settings.json")).expect("read"), "{ // comment\n}");
}
