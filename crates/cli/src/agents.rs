//! Connects the skill and hooks to the agents found on this computer.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::commands::say;
use crate::error::CliError;

const SKILL: &str = include_str!("../../../integrations/skill/folderboard/SKILL.md");
const PLUGIN: &str = include_str!("../../../integrations/opencode/folderboard.ts");
const EVENTS: [(&str, &str); 2] = [("SessionStart", "hook start"), ("Stop", "hook stop")];

/// One file to write, or to delete when `content` is `None`.
struct Change {
    path: PathBuf,
    content: Option<String>,
}

/// Lists the changes, and applies them with `yes`.
pub fn install(yes: bool) -> Result<(), CliError> {
    apply(plan(true)?, yes)
}

/// Reverses `install`.
pub fn uninstall(yes: bool) -> Result<(), CliError> {
    apply(plan(false)?, yes)
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> CliError + '_ {
    move |source| CliError::Io { path: path.to_owned(), source }
}

fn env_dir(name: &str, default: PathBuf) -> PathBuf {
    std::env::var_os(name).filter(|v| !v.is_empty()).map_or(default, PathBuf::from)
}

fn plan(install: bool) -> Result<Vec<Change>, CliError> {
    let home = std::env::var_os("FOLDERBOARD_HOME").map(PathBuf::from).or_else(dirs::home_dir);
    let home = home.ok_or(CliError::NoHome)?;
    let claude = env_dir("CLAUDE_CONFIG_DIR", home.join(".claude"));
    let codex = env_dir("CODEX_HOME", home.join(".codex"));
    let opencode = home.join(".config/opencode");
    let exe = executable()?;
    let mut changes = Vec::new();
    if claude.is_dir() {
        changes.push(text_file(claude.join("skills/folderboard/SKILL.md"), SKILL, install));
        changes.extend(hooks_file(claude.join("settings.json"), &exe, install)?);
    }
    if codex.is_dir() {
        changes.extend(hooks_file(codex.join("hooks.json"), &exe, install)?);
    }
    if codex.is_dir() || opencode.is_dir() {
        changes.push(text_file(home.join(".agents/skills/folderboard/SKILL.md"), SKILL, install));
    }
    if opencode.is_dir() {
        let plugin = PLUGIN.replace("\"folderboard\" // replaced by install", &json!(exe).to_string());
        changes.push(text_file(opencode.join("plugins/folderboard.ts"), &plugin, install));
    }
    changes.retain(|c| match &c.content {
        Some(new) => fs::read_to_string(&c.path).ok().as_deref() != Some(new),
        None => c.path.exists(),
    });
    Ok(changes)
}

fn text_file(path: PathBuf, content: &str, install: bool) -> Change {
    Change { path, content: install.then(|| content.to_owned()) }
}

/// Forward slashes work in every Windows shell that agents use; backslashes do not.
fn executable() -> Result<String, CliError> {
    let path = std::env::current_exe()?.display().to_string();
    Ok(if cfg!(windows) { path.replace('\\', "/") } else { path })
}

fn hooks_file(path: PathBuf, exe: &str, install: bool) -> Result<Option<Change>, CliError> {
    let existed = path.exists();
    if !existed && !install {
        return Ok(None);
    }
    let source = if existed { fs::read_to_string(&path).map_err(io(&path))? } else { "{}".into() };
    let mut root: Value =
        serde_json::from_str(&source).map_err(|source| CliError::Settings { path: path.clone(), source })?;
    let before = root.clone();
    edit_hooks(&mut root, exe, install).ok_or_else(|| CliError::Structure(path.clone()))?;
    if root == before {
        return Ok(None);
    }
    let content = serde_json::to_string_pretty(&root)? + "\n";
    let emptied = !install && root.as_object().is_some_and(Map::is_empty);
    Ok(Some(Change { path, content: (!emptied).then_some(content) }))
}

fn is_ours(group: &Value) -> bool {
    let hooks = group["hooks"].as_array().map(Vec::as_slice).unwrap_or_default();
    hooks
        .iter()
        .filter_map(|h| h["command"].as_str())
        .any(|c| c.contains("folderboard") && EVENTS.iter().any(|(_, args)| c.ends_with(args)))
}

/// Rewrites only our own entries; `None` when the file is not shaped as expected.
fn edit_hooks(root: &mut Value, exe: &str, install: bool) -> Option<()> {
    let root = root.as_object_mut()?;
    let hooks = root.entry("hooks").or_insert_with(|| json!({})).as_object_mut()?;
    let program = if exe.contains(' ') { format!("\"{exe}\"") } else { exe.to_owned() };
    for (event, args) in EVENTS {
        let groups = hooks.entry(event).or_insert_with(|| json!([])).as_array_mut()?;
        groups.retain(|g| !is_ours(g));
        if install {
            let command = format!("{program} {args}");
            groups.push(json!({ "hooks": [{ "type": "command", "command": command, "timeout": 10 }] }));
        }
        if groups.is_empty() {
            hooks.shift_remove(event);
        }
    }
    if hooks.is_empty() {
        root.shift_remove("hooks");
    }
    Some(())
}

fn apply(changes: Vec<Change>, yes: bool) -> Result<(), CliError> {
    if changes.is_empty() {
        return say("nothing to change");
    }
    for change in &changes {
        let verb = match (&change.content, change.path.exists()) {
            (None, _) => "delete",
            (Some(_), true) => "update",
            (Some(_), false) => "create",
        };
        say(&format!("{verb} {}", change.path.display()))?;
        if yes {
            write(change)?;
        }
    }
    say(if yes {
        "done: restart your agents; in Codex, approve the hooks with /hooks"
    } else {
        "nothing changed yet: run again with --yes to apply"
    })
}

fn write(change: &Change) -> Result<(), CliError> {
    let path = &change.path;
    let Some(content) = &change.content else {
        fs::remove_file(path).map_err(io(path))?;
        // Only succeeds on the folder we created, once it is empty.
        if let Some(dir) = path.parent().filter(|d| d.ends_with("folderboard")) {
            let _ = fs::remove_dir(dir);
        }
        return Ok(());
    };
    // Settings are often symlinks into a dotfiles repo: write the target, keep the link.
    let path = &fs::canonicalize(path).unwrap_or_else(|_| path.clone());
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir).map_err(io(dir))?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(io(path))?;
    tmp.write_all(content.as_bytes()).map_err(io(path))?;
    if let Ok(meta) = fs::metadata(path) {
        tmp.as_file().set_permissions(meta.permissions()).map_err(io(path))?;
    }
    tmp.persist(path).map_err(|e| CliError::Io { path: path.clone(), source: e.error })?;
    Ok(())
}
