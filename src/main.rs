use clap::{Parser, Subcommand};
use learn_clap::todo;

/// A simple command-line Todo application written in Rust
#[derive(Parser)]
#[clap(name = "Todo CLI")]
#[clap(version = "1.0")]
#[clap(author = "yyn <yince_boulevard@petalmail.com>")]
struct Cli {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new task
    Add {
        /// The task description
        task: String,
    },
    /// List all tasks
    List,
    /// Mark a task as done
    Done {
        /// The task ID
        id: u32,
    },
    /// Delete a task
    Delete {
        /// The task ID
        id: u32,
    },
    /// Clear all tasks
    Clear {
        /// Confirm deletion
        #[clap(short, long)]
        confirm: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    let mut todos = todo::load();

    match &cli.command {
        Commands::Add { task } => {
            todo::add(&mut todos, task.to_string());
            println!("Task added");
        }
        Commands::List => {
            todo::list(&todos);
        }
        Commands::Done { id } => {
            todo::mark_done(&mut todos, *id);
            println!("Task marked as done");
        }
        Commands::Delete { id } => {
            todo::delete(&mut todos, *id);
            println!("Task deleted");
        }
        Commands::Clear { confirm } => {
            if *confirm {
                todo::clear(&mut todos);
                println!("All tasks cleared");
            } else {
                println!("Please confirm deletion by passing --confirm");
            }
        }
    }
}
