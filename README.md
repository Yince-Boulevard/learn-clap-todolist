# learn clap by example(todo list)

A simple command-line Todo application written in Rust using the clap library for argument parsing.

## Description

This project demonstrates how to use the clap library to create a command-line interface for a Todo application. It showcases various clap features including subcommands, arguments, and flags.

## Features

- Add new tasks to your todo list
- List all tasks with their status
- Mark tasks as done
- Delete individual tasks
- Clear all tasks with confirmation

## Prerequisites

- Rust (with Cargo)

## dependencies

- clap
- serde
- serde_json

## Installation

```bash
git clone <repository-url>
cd learn_clap
```

## Usage

All commands follow the pattern:

```bash
cargo run -- [command] [arguments]
```

### Available Commands

1. **Add a task**

   ```bash
   cargo run -- add "Your task description"
   ```

2. **List all tasks**

   ```bash
   cargo run -- list
   ```

3. **Mark a task as done**

   ```bash
   cargo run -- done <task_id>
   ```

4. **Delete a task**

   ```bash
   cargo run -- delete <task_id>
   ```

5. **Clear all tasks**
   ```bash
   cargo run -- clear --confirm
   ```

### Examples

```bash
# Add tasks
cargo run -- add "Learn Rust"
cargo run -- add "Build a CLI app with clap"

# List tasks
cargo run -- list

# Mark task #1 as done
cargo run -- done 1

# Delete task #2
cargo run -- delete 2

# Clear all tasks (requires confirmation)
cargo run -- clear --confirm
```

## Data Storage

Tasks are stored in a local `todos.json` file in the project root directory.
For the future, You can use a database to store the tasks.
