use std::io;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
    pub id: usize,
    pub text: String,
    pub done: bool,
}

/// Appends a new todo with the next free id.
pub fn add(todos: &mut Vec<Todo>, text: String) {
    let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    todos.push(Todo { id, text, done: false });
}

/// Marks the todo with the given id as done.
pub fn done(todos: &mut [Todo], id: usize) -> io::Result<()> {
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
