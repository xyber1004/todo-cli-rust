use std::{fs, io};

use crate::todo::Todo;

const FILE: &str = "todos.json";

pub fn load() -> io::Result<Vec<Todo>> {
    match fs::read_to_string(FILE) {
        Ok(contents) => Ok(serde_json::from_str(&contents)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

pub fn save(todos: &[Todo]) -> io::Result<()> {
    let json = serde_json::to_string_pretty(todos)?;

    // Write to a temp file first so a crash can't leave a half-written list
    let tmp = format!("{FILE}.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, FILE)
}
