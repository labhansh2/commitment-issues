use std::process::Command;

const CONTEXT_RADIUS: u32 = 3;

pub struct ContextLine {
    pub number: u32,
    pub text: String,
    pub is_todo: bool,
}

pub fn read_nearby(file: &str, line: u32) -> Option<Vec<ContextLine>> {
    let contents = read_staged_file(file)?;
    let lines: Vec<&str> = contents.lines().collect();
    if line == 0 || line as usize > lines.len() {
        return None;
    }

    let idx = line as usize - 1;
    let start = idx.saturating_sub(CONTEXT_RADIUS as usize);
    let end = (idx + CONTEXT_RADIUS as usize + 1).min(lines.len());

    Some(
        (start..end)
            .map(|i| ContextLine {
                number: (i + 1) as u32,
                text: lines[i].to_string(),
                is_todo: i == idx,
            })
            .collect(),
    )
}

fn read_staged_file(file: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["show", &format!(":{file}")])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}
