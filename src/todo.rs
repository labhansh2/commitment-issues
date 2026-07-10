use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MEDIUM",
            Self::High => "HIGH",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Todo {
    pub file: String,
    pub line: u32,
    pub priority: Option<Priority>,
    pub task: String,
}

static PRIORITY_TODO_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)todo\s*:\s*(low|medium|high)\s*:\s*(.+)$").unwrap()
});

static PLAIN_TODO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)todo\s*:\s*(.+)$").unwrap());

pub fn find_in_line(line: &str) -> Option<(Option<Priority>, String)> {
    if let Some(caps) = PRIORITY_TODO_RE.captures(line) {
        let priority = Priority::from_str(caps.get(1)?.as_str())?;
        let task = caps.get(2)?.as_str().trim().to_string();
        if task.is_empty() {
            return None;
        }
        return Some((Some(priority), task));
    }

    let caps = PLAIN_TODO_RE.captures(line)?;
    let task = caps.get(1)?.as_str().trim().to_string();
    if task.is_empty() {
        return None;
    }
    Some((None, task))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_priority_todo() {
        let (priority, task) = find_in_line("// todo: high: fix this").unwrap();
        assert_eq!(priority, Some(Priority::High));
        assert_eq!(task, "fix this");
    }

    #[test]
    fn parses_plain_todo() {
        let (priority, task) = find_in_line("// todo: add tests").unwrap();
        assert_eq!(priority, None);
        assert_eq!(task, "add tests");
    }

    #[test]
    fn priority_todo_takes_precedence() {
        let (priority, task) = find_in_line("// todo: high: fix this").unwrap();
        assert_eq!(priority, Some(Priority::High));
        assert_eq!(task, "fix this");
    }

    #[test]
    fn parses_todos_with_spaced_colons() {
        let (priority, task) = find_in_line("// todo : high : fix this").unwrap();
        assert_eq!(priority, Some(Priority::High));
        assert_eq!(task, "fix this");

        let (priority, task) = find_in_line("// todo : add tests").unwrap();
        assert_eq!(priority, None);
        assert_eq!(task, "add tests");
    }
}
