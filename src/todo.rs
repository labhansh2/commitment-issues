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
    pub priority: Priority,
    pub content: String,
}

static TODO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)todo:\s*(low|medium|high)").unwrap());

pub fn find_in_line(line: &str) -> Option<Priority> {
    TODO_RE
        .captures(line)
        .and_then(|caps| Priority::from_str(caps.get(1)?.as_str()))
}
