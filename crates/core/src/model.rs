use serde::Serialize;

use crate::Date;

/// Progress state of an item, one checkbox character each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Todo,
    Doing,
    Done,
    Blocked,
}

impl State {
    pub(crate) fn from_mark(mark: char) -> Option<Self> {
        match mark {
            ' ' => Some(Self::Todo),
            '/' => Some(Self::Doing),
            'x' | 'X' => Some(Self::Done),
            '!' => Some(Self::Blocked),
            _ => None,
        }
    }

    /// The character between the brackets.
    pub fn mark(self) -> char {
        match self {
            Self::Todo => ' ',
            Self::Doing => '/',
            Self::Done => 'x',
            Self::Blocked => '!',
        }
    }
}

/// Who a section is about. Unknown headings are kept as `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Task,
    Me,
    Client,
    Other,
}

impl Role {
    pub(crate) fn from_heading(heading: &str) -> Self {
        match heading.trim().to_lowercase().as_str() {
            "task" | "tasks" | "work" | "lavori" | "attività" => Self::Task,
            "me" | "mine" | "io" | "da fare io" => Self::Me,
            "client" | "customer" | "cliente" => Self::Client,
            _ => Self::Other,
        }
    }

    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Task => "Task",
            Self::Me => "Me",
            Self::Client => "Client",
            Self::Other => "Other",
        }
    }
}

/// One checkbox line. `line` is its zero-based position in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub line: usize,
    pub state: State,
    pub text: String,
    pub percent: Option<u8>,
    pub due: Option<Date>,
}

/// A `## Heading` with its items; `archived` counts pruned finished items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Section {
    pub heading: String,
    pub role: Role,
    pub items: Vec<Item>,
    pub archived: u32,
}

/// A parsed `BOARD.md`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Board {
    pub title: String,
    pub recap: String,
    pub start: Option<Date>,
    pub due: Option<Date>,
    pub sections: Vec<Section>,
}
