// A simple ToDo List Manager in Rust, I made this to practice use of structs and methods in Rust

//importing necessary libraries for input/output operations
use std::io::{self};

//Defines the structure of a Task
struct Task{
    name: String,
    completed: bool,
}

//Defines the structure of a TaskManager
struct TaskManager{
    tasks: Vec<Task>,
}

//Implements the methods for the TaskManager
impl TaskManager {

    //Standard constructor for the TaskManager
    fn new() -> Self {
        TaskManager {
            tasks: Vec::new(),
        }
    }

    //Method to add a task to the TaskManager
    fn add_task(&mut self, name: String) {
        let task = Task {
            name,
            completed: false,
        };
        self.tasks.push(task);
    }

    fn display_tasks(&self) {
        println!("\nTask Manager:");
        for (index, task) in self.tasks.iter().enumerate() {
            let status = if task.completed { "Completed" } else { "Pending" };
            println!("{}. {} [{}]", index + 1, task.name, status);
        }
    }

    fn mark_task_completed(&mut self, index: usize) {
        if let Some(task) = self.tasks.get_mut(index) {
            task.completed = true;
            println!("Task '{}' marked as completed!", task.name);
        } else {
            println!("Invalid task index!");
        }
    }
}

fn main(){

    let mut task_manager = TaskManager::new();
    println!("Welcome to the ToDo List Manager!");

    loop {
        println!("\nPlease choose an option:");
        println!("1. Add a task");
        println!("2. Display tasks");
        println!("3. Mark a task as completed");
        println!("4. Exit");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Failed to read input");
        let choice = choice.trim();

        match choice {
            "1" => {
                println!("Enter the task name:");
                let mut task_name = String::new();
                io::stdin().read_line(&mut task_name).expect("Failed to read input");
                let task_name = task_name.trim().to_string();
                task_manager.add_task(task_name);
                println!("Task added successfully!");
            },
            "2" => {
                task_manager.display_tasks();
            },
            "3" => {
                println!("Enter the index of the task to mark as completed:");
                let mut index_input = String::new();
                io::stdin().read_line(&mut index_input).expect("Failed to read input");
                let index: usize = index_input.trim().parse().expect("Failed to parse index");
                task_manager.mark_task_completed(index);
            },
            "4" => {
                println!("Exiting the Task Manager. Goodbye!");
                break;
            },
            _ => {
                println!("Invalid option, please try again.");
            }
        }
    }
}