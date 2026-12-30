use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs the real binary in `dir`, with `home` as an isolated home folder.
pub fn run(dir: &Path, home: &Path, args: &[&str], stdin: &str) -> (bool, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_folderboard"))
        .args(args)
        .current_dir(dir)
        .env("FOLDERBOARD_HOME", home)
        .env_remove("CLAUDE_CONFIG_DIR")
        .env_remove("CODEX_HOME")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary starts");
    let mut pipe = child.stdin.take().expect("stdin");
    // A command that does not read stdin may already have closed it.
    let _ = pipe.write_all(stdin.as_bytes());
    drop(pipe);
    let out = child.wait_with_output().expect("binary ends");
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.success(), text(&out.stdout), text(&out.stderr))
}
