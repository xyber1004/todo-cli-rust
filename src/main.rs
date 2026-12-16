mod cli;
mod storage;
mod todo;
mod ui;

use std::{io, process::ExitCode};

use clap::Parser;

use cli::{Cli, Command};

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            ui::print_error(&e);
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> io::Result<()> {
    let mut todos = storage::load()?;

    match cli.command {
        Command::Add { text } => {
            todo::add(&mut todos, text);
            storage::save(&todos)?;
            if let Some(added) = todos.last() {
                ui::print_added(added);
            }
        }
        Command::List => ui::print_todos(&todos),
        Command::Done { id } => {
            todo::done(&mut todos, id)?;
            storage::save(&todos)?;
            if let Some(finished) = todos.iter().find(|t| t.id == id) {
                ui::print_done(finished);
            }
        }
    }

    Ok(())
}
