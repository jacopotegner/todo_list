🦀 Rust ToDo List Manager

A simple, interactive Command Line Interface (CLI) application built to manage daily tasks. This was developed as a hands-on project to master the fundamental building blocks of the Rust programming language.

🎯 Purpose

The main goal of this project was to transition from theoretical knowledge to practical application. I used this project to deeply understand:

-Structs: Modeling data with custom types (Task and TaskManager).

-Implementation Blocks (impl): Attaching logic and behaviors to structures using methods.

-Ownership & Borrowing: Managing data access through &self (immutable borrowing) and &mut self (mutable borrowing).

-Vector Management: Handling dynamic lists of data using Vec<T>.

-Pattern Matching: Using match for robust control flow based on user input.

✨ Features

-✅ Add Tasks: Quickly add new items to your list.

-📋 Display List: View all tasks with their current status (Pending/Completed).

-🔘 Mark as Done: Update task status dynamically by index.

-🔄 Interactive Loop: A continuous CLI experience until you choose to exit.

🛠️ How it Works

The program is structured into two main components:

-Task Struct: Stores the name and completion status of an individual item.

-TaskManager Struct: Acts as a container and controller, providing methods to manipulate the collection of tasks safely.

🚀 How to Run

Ensure you have Rust and Cargo installed.

Clone or download the source code.

Navigate to the project directory.

Run the following command:

cargo run

🧠 What I Learned

During the development, I focused on the piky-ness of the Rust compiler. Specifically, I practiced:

-Handling Standard I/O and cleaning strings with .trim().

-Parsing strings into usize for indexing.

-Using if let and .get_mut() for safe access to vector elements, avoiding program crashes on out-of-bounds errors.
