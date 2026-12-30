use crate::{Date, State};

/// A checkbox line split into parts, so it can be rewritten without touching the rest.
#[derive(Debug, Clone)]
pub(crate) struct ItemLine {
    /// Indentation and bullet, for example `"  - "`.
    pub lead: String,
    pub state: State,
    pub text: String,
    pub percent: Option<u8>,
    pub due: Option<Date>,
}

impl ItemLine {
    pub fn parse(line: &str) -> Option<Self> {
        let body = line.trim_start();
        let indent = &line[..line.len() - body.len()];
        let bullet = body.chars().next().filter(|c| matches!(c, '-' | '*' | '+'))?;
        let rest = body[1..].trim_start().strip_prefix('[')?;
        let mark = rest.chars().next()?;
        let state = State::from_mark(mark)?;
        let text = rest[mark.len_utf8()..].strip_prefix(']')?.trim();
        let (text, due) = split_due(text);
        let (text, percent) = match state {
            State::Doing => split_percent(text),
            _ => (text, None),
        };
        Some(Self { lead: format!("{indent}{bullet} "), state, text: text.to_owned(), percent, due })
    }

    pub fn render(&self) -> String {
        let mut out = format!("{}[{}] {}", self.lead, self.state.mark(), self.text);
        if let Some(p) = self.percent {
            out.push_str(&format!(" {p}%"));
        }
        if let Some(d) = self.due {
            out.push_str(&format!(" @{d}"));
        }
        out
    }
}

/// `done: 12`, the compact form of finished items.
pub(crate) fn archived(line: &str) -> Option<u32> {
    line.trim().strip_prefix("done:")?.trim().parse().ok()
}

/// True for lines that open or close a fenced code block.
pub(crate) fn is_fence(line: &str) -> bool {
    line.trim_start().starts_with("```")
}

fn split_last(text: &str) -> (&str, &str) {
    text.rsplit_once(' ').map_or(("", text), |(a, b)| (a.trim_end(), b))
}

fn split_due(text: &str) -> (&str, Option<Date>) {
    let (head, last) = split_last(text);
    match last.strip_prefix('@').and_then(Date::parse) {
        Some(d) => (head, Some(d)),
        None => (text, None),
    }
}

fn split_percent(text: &str) -> (&str, Option<u8>) {
    let (head, last) = split_last(text);
    let value = last.strip_suffix('%').and_then(|n| n.parse::<u8>().ok());
    match value.filter(|p| *p <= 100) {
        Some(p) => (head, Some(p)),
        None => (text, None),
    }
}
