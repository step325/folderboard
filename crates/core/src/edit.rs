use crate::line::{archived, is_fence, ItemLine};
use crate::{BoardError, Date, Role, State};

/// A single change. Queries match item text, case-insensitively; an exact match wins.
#[derive(Debug, Clone)]
pub enum Edit {
    State {
        query: String,
        state: State,
        percent: Option<u8>,
    },
    Due {
        query: String,
        due: Option<Date>,
    },
    Add {
        role: Role,
        text: String,
        due: Option<Date>,
    },
    Remove(String),
    Recap(String),
    /// Flips done/to do for the item at `line`, only if it still reads `text`.
    ToggleLine {
        line: usize,
        text: String,
    },
    /// Collapses finished items into `done: N`.
    Prune,
}

type Lines = Vec<String>;

/// Applies one edit and returns the new file, leaving every other line untouched.
pub fn apply(src: &str, edit: &Edit) -> Result<String, BoardError> {
    let eol = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Lines = src.lines().map(str::to_owned).collect();
    match edit {
        Edit::State { query, state, percent } => change(&mut lines, query, |i| {
            i.state = *state;
            i.percent = percent.filter(|_| *state == State::Doing);
        })?,
        Edit::Due { query, due } => change(&mut lines, query, |i| i.due = *due)?,
        Edit::Add { role, text, due } => add(&mut lines, *role, text, *due)?,
        Edit::Remove(query) => {
            let (at, _) = find(&lines, query)?;
            lines.remove(at);
        }
        Edit::Recap(text) => set_recap(&mut lines, text)?,
        Edit::ToggleLine { line, text } => toggle(&mut lines, *line, text)?,
        Edit::Prune => lines = prune(lines),
    }
    Ok(lines.join(eol) + eol)
}

/// Item lines outside code fences, with their position.
fn items(lines: &[String]) -> Vec<(usize, ItemLine)> {
    let mut fenced = false;
    let mut out = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        if is_fence(line) {
            fenced = !fenced;
        } else if let (false, Some(item)) = (fenced, ItemLine::parse(line)) {
            out.push((n, item));
        }
    }
    out
}

fn find(lines: &[String], query: &str) -> Result<(usize, ItemLine), BoardError> {
    let q = query.trim().to_lowercase();
    let all = items(lines);
    let exact: Vec<_> = all.iter().filter(|(_, i)| i.text.to_lowercase() == q).cloned().collect();
    let mut hits = if exact.is_empty() && !q.is_empty() {
        all.into_iter().filter(|(_, i)| i.text.to_lowercase().contains(&q)).collect()
    } else {
        exact
    };
    if hits.len() > 1 {
        let matches = hits.iter().map(|(_, i)| i.text.as_str()).collect::<Vec<_>>().join("; ");
        return Err(BoardError::Ambiguous { query: query.to_owned(), matches });
    }
    hits.pop().ok_or_else(|| BoardError::NotFound(query.to_owned()))
}

fn change(lines: &mut Lines, query: &str, f: impl FnOnce(&mut ItemLine)) -> Result<(), BoardError> {
    let (at, mut item) = find(lines, query)?;
    f(&mut item);
    lines[at] = item.render();
    Ok(())
}

fn toggle(lines: &mut Lines, at: usize, text: &str) -> Result<(), BoardError> {
    let found = items(lines).into_iter().find(|(n, i)| *n == at && i.text == text);
    let (_, mut item) = found.ok_or(BoardError::Stale)?;
    item.state = if item.state == State::Done { State::Todo } else { State::Done };
    item.percent = None;
    lines[at] = item.render();
    Ok(())
}

fn single_line(text: &str) -> Result<&str, BoardError> {
    let t = text.trim();
    if t.is_empty() || t.contains(char::is_control) {
        return Err(BoardError::InvalidText);
    }
    Ok(t)
}

fn add(lines: &mut Lines, role: Role, text: &str, due: Option<Date>) -> Result<(), BoardError> {
    let text = single_line(text)?.to_owned();
    let item = ItemLine { lead: "- ".into(), state: State::Todo, text, percent: None, due };
    let is_role = |l: &String| l.strip_prefix("## ").is_some_and(|h| Role::from_heading(h) == role);
    let Some(head) = lines.iter().position(is_role) else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(format!("## {}", role.heading()));
        lines.push(item.render());
        return Ok(());
    };
    let end = section_end(lines, head);
    let last = (head..end).rev().find(|n| *n == head || ItemLine::parse(&lines[*n]).is_some());
    lines.insert(last.unwrap_or(head) + 1, item.render());
    Ok(())
}

fn section_end(lines: &[String], head: usize) -> usize {
    let next = lines[head + 1..].iter().position(|l| l.starts_with("## "));
    next.map_or(lines.len(), |n| head + 1 + n)
}

fn set_recap(lines: &mut Lines, text: &str) -> Result<(), BoardError> {
    let recap = format!("> {}", single_line(text)?);
    let header = lines.iter().position(|l| l.starts_with("## ")).unwrap_or(lines.len());
    let first = lines[..header].iter().position(|l| l.starts_with('>'));
    if let Some(at) = first {
        let len = lines[at..header].iter().take_while(|l| l.starts_with('>')).count();
        lines.splice(at..at + len, [recap]);
    } else {
        let at = lines[..header].iter().position(|l| l.starts_with("# ")).map_or(0, |t| t + 1);
        lines.insert(at, recap);
    }
    Ok(())
}

fn prune(lines: Lines) -> Lines {
    let finished: Vec<usize> =
        items(&lines).into_iter().filter(|(_, i)| i.state == State::Done).map(|(n, _)| n).collect();
    let mut out: Lines = Vec::new();
    let (mut head, mut count) = (None, 0);
    for (n, line) in lines.into_iter().enumerate() {
        if line.starts_with("## ") {
            close_section(&mut out, head, count);
            (head, count) = (Some(out.len()), 0);
            out.push(line);
        } else if head.is_some() && finished.contains(&n) {
            count += 1;
        } else if let (Some(_), Some(n)) = (head, archived(&line)) {
            count += n;
        } else {
            out.push(line);
        }
    }
    close_section(&mut out, head, count);
    out
}

fn close_section(out: &mut Lines, head: Option<usize>, count: u32) {
    let Some(head) = head.filter(|_| count > 0) else { return };
    let last = (head..out.len()).rev().find(|n| !out[*n].trim().is_empty()).unwrap_or(head);
    out.insert(last + 1, format!("done: {count}"));
}
