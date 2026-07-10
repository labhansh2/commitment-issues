use colored::Colorize;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const HOOK_MARKER: &str = "# commitment-issues pre-commit hook";

pub fn install() -> Result<(), String> {
    let hook_path = hook_path()?;
    let binary = current_binary()?;

    if hook_path.exists() {
        let existing = fs::read_to_string(&hook_path).map_err(|e| e.to_string())?;
        if existing.contains(HOOK_MARKER) {
            return Err("pre-commit hook already installed".into());
        }
        return Err(format!(
            "pre-commit hook already exists at {} — remove it first or use `uninstall-hook`",
            hook_path.display()
        ));
    }

    let script = format!(
        "#!/bin/sh\n{HOOK_MARKER}\nexec \"{binary}\"\n"
    );

    fs::write(&hook_path, script).map_err(|e| e.to_string())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&hook_path)
            .map_err(|e| e.to_string())?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&hook_path, perms).map_err(|e| e.to_string())?;
    }

    println!(
        "Installed pre-commit hook at {}",
        hook_path.display().to_string().green()
    );
    Ok(())
}

pub fn uninstall() -> Result<(), String> {
    let hook_path = hook_path()?;

    if !hook_path.exists() {
        return Err("no pre-commit hook found".into());
    }

    let existing = fs::read_to_string(&hook_path).map_err(|e| e.to_string())?;
    if !existing.contains(HOOK_MARKER) {
        return Err(format!(
            "pre-commit hook at {} was not installed by commitment-issues",
            hook_path.display()
        ));
    }

    fs::remove_file(&hook_path).map_err(|e| e.to_string())?;
    println!(
        "Removed pre-commit hook from {}",
        hook_path.display().to_string().green()
    );
    Ok(())
}

fn hook_path() -> Result<PathBuf, String> {
    let git_dir = Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !git_dir.status.success() {
        return Err("not inside a git repository".into());
    }

    let git_dir = String::from_utf8_lossy(&git_dir.stdout).trim().to_string();
    Ok(PathBuf::from(git_dir).join("hooks").join("pre-commit"))
}

fn current_binary() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.into_os_string()
        .into_string()
        .map_err(|_| "binary path contains invalid UTF-8".to_string())
}
