use clap::Parser;

mod commands;
mod models;
mod storage;

fn main() {
    let cli = commands::Cli::parse();

    match &cli.command {
        commands::Commands::Add { task } => {}
        commands::Commands::List => {}
        commands::Commands::Done { id } => {}
        commands::Commands::Remove { id } => {}
    }
}
