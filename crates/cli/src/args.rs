use clap::{Parser, Subcommand, ValueEnum};
use folderboard_core::Role;

/// Read and update BOARD.md. Works from any subfolder of the project.
#[derive(Debug, Parser)]
#[command(name = "folderboard", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create BOARD.md in the current folder
    Init { title: Option<String> },
    /// Print open items, progress and deadline
    Show {
        /// Whole board and metrics as JSON
        #[arg(long)]
        json: bool,
    },
    /// Set progress or state: 60%, todo, doing, blocked, done
    Set { item: String, state: String },
    /// Mark an item as finished
    Done { item: String },
    /// Add an item, with an optional @YYYY-MM-DD
    Add { section: Section, text: String, date: Option<String> },
    /// Change an item's date, or "none" to clear it
    Due { item: String, date: String },
    /// Remove an item
    Rm { item: String },
    /// Replace the one-line recap
    Recap { text: String },
    /// Collapse finished items into a count
    Prune,
    /// Connect the skill and hooks to the agents on this computer
    Install {
        /// Apply the changes instead of listing them
        #[arg(long)]
        yes: bool,
    },
    /// Remove the skill and hooks
    Uninstall {
        /// Apply the changes instead of listing them
        #[arg(long)]
        yes: bool,
    },
    /// Entry points called by agent hooks
    #[command(hide = true)]
    Hook { event: HookEvent },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum HookEvent {
    Start,
    Stop,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Section {
    Task,
    Me,
    Client,
}

impl From<Section> for Role {
    fn from(s: Section) -> Self {
        match s {
            Section::Task => Self::Task,
            Section::Me => Self::Me,
            Section::Client => Self::Client,
        }
    }
}
