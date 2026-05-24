use crate::models::Task;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter};
use std::path::Path;

const FILE_PATH: &str = "todo.json";

pub fn load_tasks() -> Vec<Task> {
    if !Path::new(FILE_PATH).exists() {
        return Vec::new();
    }

    let file = File::open(FILE_PATH).expect("[Load] Failed to open tasks file.");
    let reader = BufReader::new(file);

    serde_json::from_reader(reader).unwrap_or_else(|_| Vec::new())
}

pub fn save_tasks(tasks: &[Task]) {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(FILE_PATH)
        .expect("[Save] Failed to open tasks file.");

    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, tasks).expect("[Save] Failed to save tasks.");
}
