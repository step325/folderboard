use std::fmt::Write;

use folderboard_core::{Board, Item, Metrics, Section, State};

/// Compact text view: header, recap and open items, at most `limit` per section.
pub fn render(board: &Board, metrics: &Metrics, limit: usize) -> String {
    let mut out = format!("# {}{}\n", board.title, headline(board, metrics));
    if !board.recap.is_empty() {
        push(&mut out, format_args!("> {}", board.recap));
    }
    for section in &board.sections {
        render_section(&mut out, section, limit);
    }
    out
}

fn push(out: &mut String, line: std::fmt::Arguments<'_>) {
    // Writing to a String cannot fail.
    let _ = writeln!(out, "{line}");
}

fn headline(board: &Board, m: &Metrics) -> String {
    let mut parts = Vec::new();
    if let Some(p) = m.percent {
        parts.push(format!("{p}%"));
    }
    if let Some((due, left)) = board.due.zip(m.days_left) {
        parts.push(format!("due {due}, {left} days left"));
    }
    if let Some(gap) = m.gap {
        parts.push(format!("{gap:+} points vs time"));
    }
    if m.overdue > 0 {
        parts.push(format!("{} overdue", m.overdue));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(", "))
    }
}

fn render_section(out: &mut String, section: &Section, limit: usize) {
    let open: Vec<&Item> = section.items.iter().filter(|i| i.state != State::Done).collect();
    if open.is_empty() {
        return;
    }
    push(out, format_args!("{}:", section.heading));
    for item in open.iter().take(limit) {
        let percent = item.percent.map(|p| format!(" {p}%")).unwrap_or_default();
        let due = item.due.map(|d| format!(" @{d}")).unwrap_or_default();
        push(out, format_args!("[{}] {}{percent}{due}", item.state.mark(), item.text));
    }
    if open.len() > limit {
        push(out, format_args!("… {} more", open.len() - limit));
    }
}
