use clap::Parser;

mod commands;
mod models;
mod storage;

fn main() {
    let cli: commands::Cli = commands::Cli::parse();
    let mut tasks: Vec<models::Task> = storage::load_tasks();

    let result = match &cli.command {
        commands::Commands::Add { description } => {
            commands::add_task(&mut tasks, description);
            storage::save_tasks(&tasks);
            Ok(())
        }
        commands::Commands::List => {
            commands::list_tasks(&tasks);
            Ok(())
        }
        commands::Commands::Done { id } => {
            let result = commands::done_task(&mut tasks, *id);
            if result.is_ok() {
                storage::save_tasks(&tasks);
            }
            result
        }
        commands::Commands::Remove { id } => {
            let result = commands::remove_task(&mut tasks, *id);
            if result.is_ok() {
                storage::save_tasks(&tasks);
            }
            result
        }
    };

    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
