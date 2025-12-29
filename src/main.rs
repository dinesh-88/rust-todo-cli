use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter};
use std::path::Path;
use std::error::Error;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Task {
    id: usize,
    title: String,
    done: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    let path = Path::new("tasks.json");

    println!("📋 To-Do App");

    if args.len() < 2 {
        println!("Usage:");
        println!("  todo-cli list");
        println!("  todo-cli add \"Your task description\"");
        return Ok(());
    }

    let command = args[1].as_str();

    match command {
        "list" => {
            let tasks = load_tasks(path)?;
            if tasks.is_empty() {
                println!("No tasks found ✅");
            } else {
                println!("📋 To-Do List:");
                for task in tasks {
                    let status = if task.done { "✅" } else { "🔲" };
                    println!("{} [{}] {}", task.id, status, task.title);
                }
            }
            Ok(())
        }
        "add" => {
            if args.len() < 3 {
                println!("⚠️  Please provide a task description.");
                println!("Example: todo-cli add \"Buy milk\"");
                return Ok(());
            }
    
            let title = &args[2];
            let mut tasks = load_tasks(path)?;
    
            let new_task = Task {
                id: tasks.len() + 1,
                title: title.to_string(),
                done: false,
            };
    
            tasks.push(new_task);
            save_tasks(&tasks, path)?;
    
            println!("✅ Task added: {}", title);
            Ok(())
        }
        "done" => {
            if args.len() < 3 {
                println!("⚠️  Please provide the task ID to mark as done.");
                println!("Example: todo-cli done 2");
                return Ok(());
            }

            let id: usize = match args[2].parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("❌ Invalid ID. Please enter a number.");
                    return Ok(());
                }
            };

            let mut tasks = load_tasks(path)?;

            let mut found = false;
            for task in tasks.iter_mut() {
                if task.id == id {
                    task.done = true;
                    found = true;
                    break;
                }
            }

            if found {
                save_tasks(&tasks, path)?;
                println!("✅ Task #{} marked as done!", id);
            } else {
                println!("❌ Task with ID {} not found.", id);
            }

            Ok(())
    }
        _ => {
            println!("Unknown command: {}", command);
            println!("Try: list or add");
            Ok(())
        }
    }
}

fn save_tasks(tasks: &Vec<Task>, path: &Path) -> Result<(), Box<dyn Error>> {
    
    let file = OpenOptions::new().write(true)  .truncate(true) .create(true).open(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer(writer, tasks)?;
    Ok(())
}

fn load_tasks(path: &Path) -> Result<Vec<Task>, Box<dyn Error>> {
    if !path.exists() {
        return Ok(vec![]);
    }
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let tasks = serde_json::from_reader(reader)?;
    Ok(tasks)
}