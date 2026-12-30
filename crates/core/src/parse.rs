use crate::line::{archived, is_fence, ItemLine};
use crate::{Board, Date, Item, Role, Section};

/// Reads a board. Never fails: lines that are not part of the format are ignored.
pub fn parse(src: &str) -> Board {
    let mut board = Board::default();
    let mut fenced = false;
    for (n, line) in src.trim_start_matches('\u{feff}').lines().enumerate() {
        if is_fence(line) {
            fenced = !fenced;
        } else if !fenced {
            read_line(&mut board, n, line);
        }
    }
    board
}

fn read_line(board: &mut Board, n: usize, line: &str) {
    if let Some(h) = line.strip_prefix("## ") {
        let heading = h.trim().to_owned();
        let role = Role::from_heading(&heading);
        board.sections.push(Section { heading, role, items: Vec::new(), archived: 0 });
    } else if let Some(section) = board.sections.last_mut() {
        if let Some(count) = archived(line) {
            section.archived = section.archived.saturating_add(count);
        } else if let Some(i) = ItemLine::parse(line) {
            let ItemLine { state, text, percent, due, .. } = i;
            section.items.push(Item { line: n, state, text, percent, due });
        }
    } else {
        read_header(board, line);
    }
}

fn read_header(board: &mut Board, line: &str) {
    if let Some(t) = line.strip_prefix("# ") {
        board.title = t.trim().to_owned();
    } else if let Some(r) = line.strip_prefix('>') {
        if !board.recap.is_empty() {
            board.recap.push(' ');
        }
        board.recap.push_str(r.trim());
    } else if let Some((a, b)) = line.split_once("->").or_else(|| line.split_once('→')) {
        if let Some(due) = Date::parse(b.trim()) {
            board.start = Date::parse(a.trim());
            board.due = Some(due);
        }
    }
}
