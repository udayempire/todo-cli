use clap::{Parser, Subcommand};
use colored::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use chrono::{DateTime, Local};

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
    /// add <description> - Adds a new task
    Add { description: String },
    /// edit <id> <new_description> - Edit a task 
    Edit { id:u32, description: String },
    /// list - Lists all your current tasks
    List,
    /// mark-done <id> - Mark any of your task as done
    MarkDone { id: u32 },
    /// delete <id> - Delete a task by ID
    Delete { id: u32 },
    /// clear-done - clears all the completed tasks
    ClearDone
}

#[derive(Serialize, Deserialize, Debug)]
struct Task {
    id: u32,
    description: String,
    done: bool,
    created_at: DateTime<Local>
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

fn add_tasks(description: String) {
    let mut tasks = load_tasks();
    let new_tasks = Task {
        id: { tasks.len() as u32 } + 1,
        description,
        done: false,
        created_at: Local::now()
    };
    tasks.push(new_tasks);
    save_tasks(&tasks).expect("Failed to save tasks");
    println!("Tasks Saved Successfully✔️");
}

fn edit_tasks(id:u32, description: String){
    let mut tasks = load_tasks();
    if tasks.is_empty() {
        println!("No tasks yet! Add one using `cargo run -- add \"task description\"` ")
    }else{
        if let Some(task) = tasks.iter_mut().find(|task|task.id == id){
            task.description = description.clone();
            save_tasks(&tasks).expect("Failed to save tasks");
            println!("Successfully updated task #{} to {}",id,description)
        }else{
            println!("Failed to edit task")
        }
    }
}

fn list_tasks() {
    let tasks = load_tasks();
    if tasks.is_empty() {
        println!("No tasks yet! Add one using `cargo run -- add \"task description\"` ")
    } else {
        println!("{}", "Your Tasks🎯:".bold().cyan());
        for task in tasks {
            println!(
                "[{}] {} {}",
                task.id.to_string().yellow(),
                if task.done { "✔️ " } else { "❌" },
                task.description,
            );
        }
    }
}

fn clear_done(){
    let mut tasks = load_tasks();
    if tasks.is_empty() {
        println!("No tasks yet! Add one using `cargo run -- add \"task description\"` ")
    } else{
        let len_before = tasks.len();
        tasks.retain(|task| task.done == false );
        if tasks.len() < len_before {
            for (i , task) in tasks.iter_mut().enumerate(){
                task.id = (i+1) as u32;
            }
            save_tasks(&tasks).expect("failed to remove tasks");
            println!("cleared all the completed tasks")
        }else{
            println!("No tasks to clear")
        }
    }
}

fn mark_done(id: u32) {
    let mut tasks = load_tasks();
    if tasks.is_empty() {
        println!("No tasks yet! Add one using `cargo run -- add \"task description\"` ")
    } else {
        if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
            task.done = true;
            save_tasks(&tasks).expect("Failed to save tasks");
            println!("Task #{} marked as done!✔️", id)
        } else {
            println!("task with ID {} not found", id)
        }
    }
}

fn delete_tasks(id: u32) {
    let mut tasks = load_tasks();
    if tasks.is_empty() {
        println!("No tasks found to delete !")
    } else {
        let len_before = tasks.len();
        tasks.retain(|task| task.id != id);
        if tasks.len() < len_before {
            for (i, task) in tasks.iter_mut().enumerate() {
                task.id = (i + 1) as u32;
            }
            save_tasks(&tasks).expect("Failed to delete task");
            println!("Deleted task # {}", id);
        } else {
            println!("Task with ID {} not found!", id)
        }
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Add { description } => add_tasks(description),
        Commands::Edit { id, description } => edit_tasks(id, description),
        Commands::List => list_tasks(),
        Commands::MarkDone { id } => mark_done(id),
        Commands::ClearDone => clear_done(),
        Commands::Delete { id } => delete_tasks(id),
    }
}
