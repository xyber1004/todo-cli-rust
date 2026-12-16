use clap::{Parser, Subcommand};

/// A tiny todo list for your terminal
#[derive(Parser, Debug)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Add a new todo
    Add { text: String },
    /// Show all todos
    List,
    /// Mark a todo as done
    Done { id: usize },
}
