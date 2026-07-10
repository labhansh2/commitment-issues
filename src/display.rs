use crate::todo::{Priority, Todo};
use colored::Colorize;

pub fn print_todos(todos: &[Todo]) {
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
        let badge = priority_badge(todo.priority);
        println!(
            "  {}  {}:{}",
            badge,
            todo.file.cyan(),
            todo.line.to_string().bright_black()
        );
        println!("        {}", dim_content(&todo.content));
    }

    println!();
}

fn priority_badge(priority: Priority) -> colored::ColoredString {
    match priority {
        Priority::Low => priority.label().green().bold(),
        Priority::Medium => priority.label().yellow().bold(),
        Priority::High => priority.label().red().bold(),
    }
}
fn dim_content(content: &str) -> colored::ColoredString {
    content.bright_black()
}

