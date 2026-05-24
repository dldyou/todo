use clap::{Parser, Subcommand};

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
        task: String,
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
