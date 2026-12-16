//! Everything that gets printed to the terminal.
//!
//! `anstream` strips the colors when output is piped or `NO_COLOR` is set.

use std::io;

use anstream::{eprintln, println};
use anstyle::{AnsiColor, Style};
use cli_table::{Cell, CellStruct, Style as table_style, Table, format::Justify};

use crate::todo::Todo;

const BOLD: Style = Style::new().bold();
const DIM: Style = Style::new().dimmed();
const STRUCK: Style = Style::new().dimmed().strikethrough();
const GREEN: Style = AnsiColor::Green.on_default();
const CYAN: Style = AnsiColor::Cyan.on_default();
const RED: Style = AnsiColor::Red.on_default().bold();

const BAR_WIDTH: usize = 20;

pub fn print_todos(todos: &[Todo]) {
    if todos.is_empty() {
        println!("\n  Nothing to do yet. {DIM}Add one with: todo-cli add \"buy milk\"{DIM:#}\n");
        return;
    }

    let total = todos.len();
    let done = todos.iter().filter(|t| t.done).count();

    // TABLE IMPLEMENTATION
    let rows: Vec<Vec<CellStruct>> = todos
        .iter()
        .map(|todo| {
            vec![
                todo.id.cell().justify(Justify::Right),
                todo.text.as_str().cell(),
                if todo.done { "x" } else { "" }
                    .cell()
                    .justify(Justify::Center),
            ]
        })
        .collect();

    let table = rows
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "Task".cell().bold(true),
            "Done".cell().bold(true),
        ])
        .bold(true);
    println!("{}", table.display().unwrap());

    // Right-align ids so the text lines up once ids reach two digits
    // let id_width = todos
    //     .iter()
    //     .map(|t| t.id)
    //     .max()
    //     .unwrap_or(0)
    //     .to_string()
    //     .len();

    // println!("\n  {BOLD}Todos{BOLD:#}\n");
    // for Todo { id, text, done } in todos {
    //     if *done {
    //         println!("  {GREEN}✔{GREEN:#} {DIM}{id:>id_width$}{DIM:#}  {STRUCK}{text}{STRUCK:#}");
    //     } else {
    //         println!("  {CYAN}○{CYAN:#} {DIM}{id:>id_width$}{DIM:#}  {text}");
    //     }
    // }

    let filled = done * BAR_WIDTH / total;
    let (full, rest) = ("━".repeat(filled), "─".repeat(BAR_WIDTH - filled));
    println!("\n  {GREEN}{full}{GREEN:#}{DIM}{rest}  {done}/{total} done{DIM:#}\n");
}

pub fn print_added(todo: &Todo) {
    println!(
        "{CYAN}+{CYAN:#} Added {DIM}#{}{DIM:#} {}",
        todo.id, todo.text
    );
}

pub fn print_done(todo: &Todo) {
    println!(
        "{GREEN}✔{GREEN:#} Done {DIM}#{}{DIM:#} {}",
        todo.id, todo.text
    );
}

pub fn print_error(error: &io::Error) {
    eprintln!("{RED}error:{RED:#} {error}");
}
