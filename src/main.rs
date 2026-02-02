use std::env;
use std::fs;

use serde::{Deserialize, Serialize};

const FILE_NAME: &str = "tasks.json";

#[derive(Debug, Serialize, Deserialize)]
struct Task {
    id: usize,
    name: String,
    done: bool,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    //Task strorage area basically
    // let mut tasks: Vec<Task> = Vec::new();
    let mut tasks = load_tasks();

    if args.len() < 2 {
        print_help();
        return;
    }

    match args[1].as_str() {
        "add" => {
            if args.len() < 3 {
                println!("X Please provide a task to add.");
                return;
            }

            let task_name = args[2..].join(" ");

            let task = Task {
                id: tasks.len() + 1,
                name: task_name,
                done: false,
            };

            tasks.push(task);

            save_tasks(&tasks);

            println!("Task added successfully!");
        }

        "list" => {
            if tasks.is_empty() {
                println!("XX No tasks found.");
            } else {
                println!(" Your Tasks: ");

                for task in &tasks {
                    let status = if task.done { "✅" } else { "❌" };

                    println!("{}. [{}] {}", task.id, status, task.name);
                }
            }
            // println!("Task list feature coming soon...");
        }

        "done" => {
            if args.len() < 3 {
                println!("XX Please provide task id.");
                return;
            }

            let id: usize = args[2].parse().unwrap();

            let mut found = false;

            for task in &mut tasks {
                if task.id == id {
                    task.done = true;
                    found = true;
                    break;
                }
            }

            if found {
                save_tasks(&tasks);
                println!("# Marked task {} as completed!", id);
            } else {
                println!("XX Task with id {} not found.", id);
            }
        }

        "delete" => {
            if args.len() < 3 {
                println!("XX Please provide task id.");
                return;
            }

            let id: usize = args[2].parse().unwrap();

            let original_len = tasks.len();

            //this removes task by filtering everything except this id
            tasks.retain(|task| task.id != id);

            if tasks.len() == original_len { 
                println!("X Task with id {} not found.", id);
                return;
            }

            //reassigning the ids after deletuon is done
            for (index, task) in tasks.iter_mut().enumerate() {
                task.id = index + 1;
            }

            save_tasks(&tasks);

            println!("# Deleted task {} successfully", id);
        }

        _ => {
            println!("!X Unknown command.");
            print_help();
        }
    }
}

fn save_tasks(tasks: &Vec<Task>) {
    let json = serde_json::to_string_pretty(tasks).unwrap();

    fs::write(FILE_NAME, json).unwrap();
}

fn load_tasks() -> Vec<Task> {
    let data = fs::read_to_string(FILE_NAME);

    match data {
        Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| Vec::new()),
        Err(_) => Vec::new(),
    }
}

fn print_help() {
    println!("XX Rusty Assistant - Task Manager");
    println!("Usage:");
    println!("  add <task>   Add a new task");
    println!("  list         Show all tasks");
}
