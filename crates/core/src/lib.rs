//! Parser, metrics and safe edits for `BOARD.md`, the file behind Folderboard.

mod date;
mod edit;
mod error;
mod line;
mod metrics;
mod model;
mod parse;
mod private;
mod store;

pub use date::Date;
pub use edit::{apply, Edit};
pub use error::BoardError;
pub use metrics::Metrics;
pub use model::{Board, Item, Role, Section, State};
pub use parse::parse;
pub use private::state_dir;
pub use store::{create, empty_board, find_board, read, replace, update, BOARD_FILE};
