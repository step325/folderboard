use std::io::Write;
use std::path::PathBuf;

use folderboard_core::{create, find_board, parse, read, update, Date, Edit, Metrics, State};

use crate::args::{Cli, Command};
use crate::error::CliError;
use crate::{agents, hook, summary};

/// Runs one command.
pub fn run(cli: Cli) -> Result<(), CliError> {
    match cli.command {
        Command::Init { title } => init(title),
        Command::Show { json } => show(json),
        Command::Set { item, state } => edit(set(item, &state)?),
        Command::Done { item } => edit(Edit::State { query: item, state: State::Done, percent: None }),
        Command::Add { section, text, date } => {
            let due = date.as_deref().map(parse_date).transpose()?;
            edit(Edit::Add { role: section.into(), text, due })
        }
        Command::Due { item, date } => {
            let due = if date == "none" { None } else { Some(parse_date(&date)?) };
            edit(Edit::Due { query: item, due })
        }
        Command::Rm { item } => edit(Edit::Remove(item)),
        Command::Recap { text } => edit(Edit::Recap(text)),
        Command::Prune => edit(Edit::Prune),
        Command::Install { yes } => agents::install(yes),
        Command::Uninstall { yes } => agents::uninstall(yes),
        Command::Hook { event } => {
            hook::run(event);
            Ok(())
        }
    }
}

/// Replaces control characters: board text could otherwise drive the terminal.
pub fn printable(text: &str) -> String {
    text.chars().map(|c| if c.is_control() && c != '\n' { '\u{fffd}' } else { c }).collect()
}

/// Prints a line. A closed pipe (`folderboard show | head`) is not an error.
pub fn say(text: &str) -> Result<(), CliError> {
    match writeln!(std::io::stdout(), "{}", printable(text)) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e.into()),
        _ => Ok(()),
    }
}

fn here() -> Result<PathBuf, CliError> {
    Ok(std::env::current_dir()?)
}

fn init(title: Option<String>) -> Result<(), CliError> {
    let dir = here()?;
    let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned());
    let title = title.or(folder).unwrap_or_else(|| "Board".into());
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let path = create(&dir, &format!("# {title}\n\n## Task\n\n## Me\n\n## Client\n"))?;
    say(&format!("created {}", path.display()))
}

fn show(json: bool) -> Result<(), CliError> {
    let board = parse(&read(&find_board(&here()?)?)?);
    let metrics = Metrics::of(&board, Date::today());
    if json {
        return say(&serde_json::json!({ "board": board, "metrics": metrics }).to_string());
    }
    say(summary::render(&board, &metrics, usize::MAX).trim_end())
}

fn edit(edit: Edit) -> Result<(), CliError> {
    let after = update(&find_board(&here()?)?, &[edit])?;
    let m = Metrics::of(&parse(&after), Date::today());
    match m.percent {
        Some(p) => say(&format!("ok ({p}%, {}/{})", m.done, m.total)),
        None => say("ok"),
    }
}

fn set(query: String, state: &str) -> Result<Edit, CliError> {
    let bad = || CliError::BadState(state.to_owned());
    let (state, percent) = match state.to_lowercase().as_str() {
        "todo" => (State::Todo, None),
        "doing" => (State::Doing, None),
        "blocked" => (State::Blocked, None),
        "done" => (State::Done, None),
        other => {
            let number = other.strip_suffix('%').unwrap_or(other);
            match number.parse::<u8>().map_err(|_| bad())? {
                100 => (State::Done, None),
                p if p < 100 => (State::Doing, Some(p)),
                _ => return Err(bad()),
            }
        }
    };
    Ok(Edit::State { query, state, percent })
}

fn parse_date(s: &str) -> Result<Date, CliError> {
    Date::parse(s.trim_start_matches('@')).ok_or_else(|| CliError::BadDate(s.to_owned()))
}
