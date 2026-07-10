use crate::context::{read_nearby, ContextLine};
use crate::todo::{Priority, Todo};
use colored::{ColoredString, Colorize};

pub fn print_todos(todos: &[Todo], detail: bool) {
    println!();
    println!(
        "{} {}",
        "⚠".yellow().bold(),
        "Remaining TODOs found in staged changes:"
            .yellow()
            .bold()
    );
    println!();

    for todo in todos {
        print_todo_header(todo);

        if detail {
            if let Some(context) = read_nearby(&todo.file, todo.line) {
                println!();
                print_context(&context);
            }
            println!();
        }
    }

    if !detail {
        println!();
    }
}

fn print_todo_header(todo: &Todo) {
    match todo.priority {
        Some(priority) => {
            println!(
                "  {}  {}:{}",
                priority_badge(priority),
                todo.file.cyan(),
                todo.line.to_string().bright_black()
            );
        }
        None => {
            println!(
                "      {}:{}",
                todo.file.cyan(),
                todo.line.to_string().bright_black()
            );
        }
    }
    println!("        {}", todo.task.bright_white());
}

fn print_context(lines: &[ContextLine]) {
    let width = lines
        .iter()
        .map(|l| l.number.to_string().len())
        .max()
        .unwrap_or(1);

    for line in lines {
        let gutter = format!("{:width$}", line.number, width = width).bright_black();
        let marker = todo_marker(line.is_todo);
        let text = if line.is_todo {
            line.text.yellow()
        } else {
            line.text.bright_black()
        };

        println!("      {marker} {gutter} │ {text}");
    }
}

fn todo_marker(is_todo: bool) -> ColoredString {
    if is_todo {
        ">".red().bold()
    } else {
        ColoredString::from(" ")
    }
}

fn priority_badge(priority: Priority) -> ColoredString {
    match priority {
        Priority::Low => priority.label().green().bold(),
        Priority::Medium => priority.label().yellow().bold(),
        Priority::High => priority.label().red().bold(),
    }
}
