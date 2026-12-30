use serde::Serialize;

use crate::{Board, Date, Item, Role, State};

/// Numbers derived from a board on a given day. Never stored in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Metrics {
    /// Average progress of the task sections.
    pub percent: Option<u8>,
    pub done: u32,
    pub total: u32,
    pub days_left: Option<i64>,
    /// Share of the start-to-due window already spent.
    pub time_percent: Option<u8>,
    /// Work minus time, in points: negative means behind schedule.
    pub gap: Option<i16>,
    /// Open items past their date, in every section.
    pub overdue: u32,
    pub blocked: u32,
}

impl Metrics {
    pub fn of(board: &Board, today: Date) -> Self {
        let (percent, done, total) = progress(board);
        let time_percent = time_spent(board, today);
        let gap = percent.zip(time_percent).map(|(w, t)| i16::from(w) - i16::from(t));
        let open = || board.sections.iter().flat_map(|s| &s.items).filter(|i| i.state != State::Done);
        Self {
            percent,
            done,
            total,
            days_left: board.due.map(|d| d.days_since(today)),
            time_percent,
            gap,
            overdue: count(open().filter(|i| i.due.is_some_and(|d| d < today))),
            blocked: count(open().filter(|i| i.state == State::Blocked)),
        }
    }
}

fn count<'a>(items: impl Iterator<Item = &'a Item>) -> u32 {
    u32::try_from(items.count()).unwrap_or(u32::MAX)
}

fn progress(board: &Board) -> (Option<u8>, u32, u32) {
    let (mut points, mut done, mut total) = (0u64, 0u32, 0u32);
    for s in board.sections.iter().filter(|s| s.role == Role::Task) {
        let finished = count(s.items.iter().filter(|i| i.state == State::Done)).saturating_add(s.archived);
        let partial: u64 = s.items.iter().filter_map(|i| i.percent).map(u64::from).sum();
        points += u64::from(finished) * 100 + partial;
        done = done.saturating_add(finished);
        total = total.saturating_add(count(s.items.iter())).saturating_add(s.archived);
    }
    let percent = points.checked_div(u64::from(total)).and_then(|p| u8::try_from(p).ok());
    (percent, done, total)
}

fn time_spent(board: &Board, today: Date) -> Option<u8> {
    let (start, due) = board.start.zip(board.due)?;
    let window = due.days_since(start);
    if window <= 0 {
        return Some(if today >= due { 100 } else { 0 });
    }
    u8::try_from((today.days_since(start) * 100 / window).clamp(0, 100)).ok()
}
