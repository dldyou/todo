use clap::{Parser, Subcommand};

use crate::models::Task;

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A Simple CLI Todo app written in Rust", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a new task
    Add {
        #[arg(short, long)]
        description: String,
    },
    /// List all tasks
    List,
    /// Mark a task as completed by its ID
    Done {
        #[arg(short, long)]
        id: usize,
    },
    /// Remove a task from the list by its ID
    Remove {
        #[arg(short, long)]
        id: usize,
    },
}

pub fn add_task(tasks: &mut Vec<Task>, description: &str) {
    let next_id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;

    tasks.push(Task {
        id: next_id,
        description: description.to_string(),
        completed: false,
    });

    println!("Added task #{next_id}: {description}");
}

pub fn list_tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No tasks yet. Add one with: todo add --description \"Rust 공부\"");
        return;
    }

    for task in tasks {
        let status = if task.completed { "x" } else { " " };
        println!("[{status}] {}. {}", task.id, task.description);
    }
}

pub fn done_task(tasks: &mut [Task], id: usize) -> Result<(), String> {
    let task = tasks
        .iter_mut()
        .find(|task| task.id == id)
        .ok_or_else(|| format!("Task #{id} was not found."))?;

    task.completed = true;
    println!("Completed task #{id}: {}", task.description);
    Ok(())
}

pub fn remove_task(tasks: &mut Vec<Task>, id: usize) -> Result<(), String> {
    let position = tasks
        .iter()
        .position(|task| task.id == id)
        .ok_or_else(|| format!("Task #{id} was not found."))?;
    let task = tasks.remove(position);

    println!("Removed task #{id}: {}", task.description);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: usize, description: &str, completed: bool) -> Task {
        Task {
            id,
            description: description.to_string(),
            completed,
        }
    }

    #[test]
    fn add_task_uses_next_available_id() {
        let mut tasks = vec![task(1, "First", false), task(3, "Third", false)];

        add_task(&mut tasks, "Fourth");

        let added = tasks.last().expect("task should be added");
        assert_eq!(added.id, 4);
        assert_eq!(added.description, "Fourth");
        assert!(!added.completed);
    }

    #[test]
    fn done_task_marks_matching_task_completed() {
        let mut tasks = vec![task(1, "First", false)];

        done_task(&mut tasks, 1).expect("task should exist");

        assert!(tasks[0].completed);
    }

    #[test]
    fn done_task_returns_error_for_missing_id() {
        let mut tasks = vec![task(1, "First", false)];

        let result = done_task(&mut tasks, 2);

        assert_eq!(result, Err("Task #2 was not found.".to_string()));
        assert!(!tasks[0].completed);
    }

    #[test]
    fn remove_task_removes_matching_task() {
        let mut tasks = vec![task(1, "First", false), task(2, "Second", false)];

        remove_task(&mut tasks, 1).expect("task should exist");

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].id, 2);
    }
}
