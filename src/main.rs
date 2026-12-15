use std::{fs, io::{self}};
use serde::{Deserialize, Serialize};
use clap::{Parser, Subcommand};

const FILE: &str = "todos.json";

/// CLI
#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Command
}

#[derive(Subcommand, Debug)]
enum Command {
    Add { text: String },
    List,
    Done { id: usize }
}

/// TODO Model
#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
    id: usize,
    text: String,
    done: bool,
}

fn print_todos(todos: &[Todo]) {
    for todo in todos {
        let mark = if todo.done { "x" } else { " " };
        println!("[{mark}] {}. {}", todo.id, todo.text)
    }
}

fn add(todos: &mut Vec<Todo>, text: String) {
    let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    todos.push(Todo { id, text, done: false });
}

fn load() -> io::Result<Vec<Todo>> {
    match fs::read_to_string(FILE) {
        Ok(contents) => Ok(serde_json::from_str(&contents)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

fn save(todos: &[Todo]) -> io::Result<()> {
    let json = serde_json::to_string_pretty(todos)?;

    // Make temp file and then save
    let tmp = format!("{FILE}.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, FILE)
}

fn done(todos: &mut [Todo], id: usize) -> io::Result<()> {
    match todos.iter_mut().find(|t| t.id == id) {
        Some(t) => {
            t.done = true;
            Ok(())
        }
        None => Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("no todo with id {id}"),
        )),
    }
}

/// MAIN
fn main() -> io::Result<()> {
    let mut todos = load()?; 
    let cli = Cli::parse();

    match cli.command {
        Command::Add { text } => {
            add(&mut todos, text);
            save(&todos)?;
        },
        Command::List => print_todos(&todos),
        Command::Done { id } => {
            done(&mut todos, id)?;
            save(&todos)?;
        },
    }

    Ok(())
}
