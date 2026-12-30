use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

use folderboard_core::{create, empty_board, parse, read, update, Board, BoardError, Date, Edit, Metrics, BOARD_FILE};
use serde::Serialize;

use crate::args::WidgetCommand;
use crate::commands::say;
use crate::error::CliError;

const EVERY: Duration = Duration::from_millis(1500);
/// Short enough that a widget removed from the desktop leaves nothing running for long.
const LONGEST_WAIT: Duration = Duration::from_secs(60);

#[derive(Debug, Serialize)]
struct View {
    version: String,
    today: Date,
    board: Option<Board>,
    metrics: Option<Metrics>,
    error: Option<Failure>,
}

#[derive(Debug, Serialize)]
struct Failure {
    stale: bool,
    message: String,
}

/// Runs one widget command and prints the state that follows it.
pub fn run(command: WidgetCommand) -> Result<(), CliError> {
    let (folder, result) = match &command {
        WidgetCommand::State { folder, version } => {
            if let Some(known) = version {
                wait_for_change(folder, known);
            }
            (folder, Ok(()))
        }
        WidgetCommand::Toggle { folder, line, text } => {
            let edit = Edit::ToggleLine { line: *line, text: text.clone() };
            (folder, update(&folder.join(BOARD_FILE), &[edit]).map(drop))
        }
        WidgetCommand::Create { folder } => {
            let title = folder.file_name().map_or_else(|| "Board".into(), |n| n.to_string_lossy());
            (folder, create(folder, &empty_board(&title)).map(drop))
        }
    };
    say(&serde_json::to_string(&view(folder, result.err()))?)
}

fn view(folder: &Path, error: Option<BoardError>) -> View {
    // Taken before reading: a change in between is then noticed at the next wait.
    let version = version(folder);
    let today = Date::today();
    let path = folder.join(BOARD_FILE);
    let (board, error) = match path.symlink_metadata() {
        Err(_) => (None, error),
        Ok(_) => match read(&path) {
            Ok(text) => (Some(parse(&text)), error),
            Err(e) => (None, error.or(Some(e))),
        },
    };
    let metrics = board.as_ref().map(|b| Metrics::of(b, today));
    let error = error.map(|e| Failure { stale: matches!(e, BoardError::Stale), message: e.to_string() });
    View { version, today, board, metrics, error }
}

fn wait_for_change(folder: &Path, known: &str) {
    let start = Instant::now();
    while version(folder) == known && start.elapsed() < LONGEST_WAIT {
        thread::sleep(EVERY);
    }
}

/// Changes with the file and with the day, because deadlines depend on both.
fn version(folder: &Path) -> String {
    let meta = folder.join(BOARD_FILE).symlink_metadata().ok();
    let file = meta.and_then(|m| {
        let modified = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        Some(format!("{}-{}", modified.as_nanos(), m.len()))
    });
    format!("{}_{}", Date::today(), file.unwrap_or_else(|| "none".into()))
}
