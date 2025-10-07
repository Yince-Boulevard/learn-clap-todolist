use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

const LEFT_MARGIN: usize = 5;
const MIDDLE_MARGIN: usize = 53;
const RIGHT_MARGIN: usize = 12;

#[derive(Serialize, Deserialize, Debug)]
pub struct Todo {
    id: u32,
    pub task: String,
    pub done: bool,
}

impl Todo {
    pub fn new(id: u32, task: String) -> Todo {
        Todo {
            id,
            task,
            done: false,
        }
    }
}

pub fn load() -> Vec<Todo> {
    if !Path::new("todos.json").exists() {
        return Vec::new();
    }

    let mut file = File::open("todos.json").expect("Unable to open file");
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .expect("Unable to read file");

    serde_json::from_str(&contents).unwrap_or_else(|_| Vec::new())
}

pub fn save(todos: &Vec<Todo>) {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("todos.json")
        .expect("Unable to open file");

    let json = serde_json::to_string(todos).expect("Unable to serialize tasks");
    file.write_all(json.as_bytes())
        .expect("Unable to write data");
}

pub fn add(todos: &mut Vec<Todo>, task: String) {
    let id = todos.len() as u32 + 1; // 简单的ID生成方式
    let new_task = Todo::new(id, task);
    todos.push(new_task);
    save(todos);
}

// 截断字符串以适应指定的显示宽度
fn truncate_to_width(s: &str, width: usize) -> String {
    let mut result = String::new();
    let mut current_width = 0;

    for c in s.chars() {
        let char_width = if c.len_utf8() > 1 { 2 } else { 1 };
        if current_width + char_width > width {
            break;
        }
        result.push(c);
        current_width += char_width;
    }

    // 如果字符串长度小于指定宽度，用空格填充
    while current_width < width {
        result.push(' ');
        current_width += 1;
    }

    result
}

pub fn list(todos: &Vec<Todo>) {
    // Top Border
    println!("{}", "=".repeat(80));

    // title in the middle
    println!("{:^80}", "Todo List");

    // seperator border
    println!("{}", "=".repeat(80));

    // header
    println!(
        "| {:<LEFT_MARGIN$} | {:<MIDDLE_MARGIN$} | {:^RIGHT_MARGIN$} |",
        "ID", "Task", "Status"
    );
    println!(
        "|{:<LEFT_MARGIN$}|{:<MIDDLE_MARGIN$}|{:>RIGHT_MARGIN$}|",
        "-".repeat(7),
        "-".repeat(55),
        "-".repeat(14)
    );

    // 打印每个任务项
    for todo in todos {
        let status_text = if todo.done { "Done" } else { "Not Done" };
        // 截断任务描述以适应列宽
        let truncated_task = truncate_to_width(&todo.task, MIDDLE_MARGIN);
        println!(
            "| {:<LEFT_MARGIN$} | {} | {:^RIGHT_MARGIN$} |",
            todo.id, truncated_task, status_text
        );
    }

    // 打印底部边框,统计总任务数
    println!("{:=^80}", todos.len());
}

pub fn mark_done(todos: &mut Vec<Todo>, id: u32) {
    if let Some(task) = todos.iter_mut().find(|todo| todo.id == id) {
        task.done = true;
        save(todos);
    } else {
        println!("Task not found");
    }
}

pub fn delete(todos: &mut Vec<Todo>, id: u32) {
    if let Some(index) = todos.iter().position(|todo| todo.id == id) {
        todos.remove(index);
        save(todos);
    } else {
        println!("Task not found");
    }
}

pub fn clear(todos: &mut Vec<Todo>) {
    todos.clear();
    save(todos);
}
