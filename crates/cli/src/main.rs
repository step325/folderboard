//! `folderboard`: read and update `BOARD.md` from any agent or shell.

mod agents;
mod args;
mod commands;
mod error;
mod hook;
mod session;
mod summary;
mod widget;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    match commands::run(args::Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("folderboard: {}", commands::printable(&e.to_string()));
            ExitCode::FAILURE
        }
    }
}
