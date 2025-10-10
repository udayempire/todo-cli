use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;

#[derive(Parser)]
#[command(
    name = "todo_cli",
    version = "1.0",
    author = "UE",
    about = "🦀 A simple CLI to manage daily tasks"
)]
struct Cli {
    #[command(subcommand)] // tells clap that this field is a subcommand
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Adds a new task
    Add { description: String },
    /// Lists all your current tasks
    List,
    /// Mark any of your task as done
    MarkDone { id: u32 },
    /// Delete a task by ID
    Delete { id: u32 }
}

#[derive(Serialize, Deserialize, Debug)]
struct Task {
    id: u32,
    description: String,
    done: bool,
}
//file-> JSON-> Vec<Task>
fn load_tasks() -> Vec<Task> {
    let path = "tasks.json";
    if !std::path::Path::new(path).exists() {
        return Vec::new();
    }
    //read the file into a string
    let data = std::fs::read_to_string(path).unwrap_or_else(|_| String::new()); //unwrap_or_else handles errors by returning empty string 
    // Convert json string back to Vec<Tasks>
    let tasks: Vec<Task> = serde_json::from_str(&data).unwrap_or_else(|_| Vec::new());
    tasks
}

fn save_tasks(tasks: &Vec<Task>) -> std::io::Result<()> {
    let json = serde_json::to_string(tasks).expect("Failed to serialize tasks");
    let mut file = File::create("tasks.json")?;
    file.write_all(json.as_bytes())?;
    Ok(()) //if all succeeds
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Add { description } => {
            let mut tasks = load_tasks();
            let new_tasks = Task {
                id: { tasks.len() as u32 } + 1,
                description,
                done: false,
            };
            tasks.push(new_tasks);
            save_tasks(&tasks).expect("Failed to save tasks");
            println!("Tasks Saved Successfully✔️");
        }
        Commands::List => {
            let tasks = load_tasks();
            if tasks.is_empty() {
                println!("No tasks yet! Add one using `cargo run -- add \"task description\"` ")
            } else {
                println!("Your Tasks🎯:");
                for task in tasks {
                    println!(
                        "[{}] {} {}",
                        task.id,
                        if task.done { "✔️ " } else { "❌" },
                        task.description
                    );
                }
            }
        }
        Commands::MarkDone { id } => {
            let mut tasks = load_tasks();
            if tasks.is_empty() {
                println!("No tasks yet! Add one using `cargo run -- add \"task description\"` ")
            } else {
                if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                    task.done = true;
                    save_tasks(&tasks).expect("Failed to save tasks");
                    println!("Task #{} marked as done!✔️",id)
                }else{
                    println!("task with ID {} not found", id)
                }
            }
        }
        Commands::Delete { id } =>{
            let mut tasks = load_tasks();
            if tasks.is_empty(){
                println!("No tasks found to delete !")
            } else {
                let len_before = tasks.len();
                tasks.retain(|task| task.id != id);
                if tasks.len() < len_before{
                    save_tasks(&tasks).expect("Failed to delete task");
                    println!("Deleted task # {}",id);
                }else{
                    println!("Task with ID {} not found!",id)
                }
            }
        }
    }
}
