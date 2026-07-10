mod context;
mod diff;
mod display;
mod hook;
mod todo;

use colored::Colorize;

use clap::{Parser, Subcommand};
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(
    name = "commitment-issues",
    about = "Warn about remaining TODOs in staged git changes before committing",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan staged changes for TODO comments (default when run as pre-commit hook)
    Check {
        /// Show nearby code context for each TODO
        #[arg(long)]
        detail: bool,
    },
    /// Install as a git pre-commit hook in the current repository
    InstallHook,
    /// Remove the pre-commit hook installed by this tool
    UninstallHook,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let result = match cli.command {
        Some(Commands::InstallHook) => hook::install(),
        Some(Commands::UninstallHook) => hook::uninstall(),
        Some(Commands::Check { detail }) => check_staged(detail),
        None => check_staged(false),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{} {}", "error:".red().bold(), err);
            ExitCode::FAILURE
        }
    }
}

fn check_staged(detail: bool) -> Result<(), String> {
    if !is_git_repo() {
        return Err("not inside a git repository".into());
    }

    let diff = run_git(&["diff", "--cached"])?;
    let todos = diff::parse_staged_diff(&diff);

    if todos.is_empty() {
        return Ok(());
    }

    display::print_todos(&todos, detail);
    Err(format!(
        "{} todo(s) found in staged changes — commit blocked. Run `git commit --no-verify` to skip.",
        todos.len()
    ))
}

fn is_git_repo() -> bool {
    run_git(&["rev-parse", "--git-dir"]).is_ok()
}

fn run_git(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("git {} failed", args.join(" "))
        } else {
            stderr
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
