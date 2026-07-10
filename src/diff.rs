use crate::todo::{find_in_line, Todo};

pub fn parse_staged_diff(diff: &str) -> Vec<Todo> {
    let mut todos = Vec::new();
    let mut current_file: Option<String> = None;
    let mut current_line: u32 = 0;

    for raw_line in diff.lines() {
        if let Some(path) = raw_line.strip_prefix("+++ b/") {
            current_file = Some(path.to_string());
            continue;
        }

        if raw_line.starts_with("@@") {
            current_line = parse_hunk_start(raw_line).unwrap_or(0);
            if hunk_has_context_line(raw_line) {
                current_line += 1;
            }
            continue;
        }

        if raw_line.starts_with('+') {
            if raw_line.starts_with("+++") {
                continue;
            }

            if let (Some(file), Some(priority)) = (&current_file, find_in_line(raw_line)) {
                todos.push(Todo {
                    file: file.clone(),
                    line: current_line,
                    priority,
                    content: raw_line[1..].trim().to_string(),
                });
            }

            current_line += 1;
        } else if raw_line.starts_with(' ') {
            current_line += 1;
        }
    }

    todos.sort_by(|a, b| {
        b.priority
            .cmp(&a.priority)
            .then_with(|| a.file.cmp(&b.file))
            .then_with(|| a.line.cmp(&b.line))
    });

    todos
}

fn parse_hunk_start(header: &str) -> Option<u32> {
    // @@ -old_start,old_count +new_start,new_count @@
    let plus_part = header.split('+').nth(1)?;
    let new_start = plus_part.split(',').next()?.trim();
    new_start.parse().ok()
}

fn hunk_has_context_line(header: &str) -> bool {
    header
        .split("@@")
        .nth(2)
        .is_some_and(|rest| rest.trim_start().starts_with(|c: char| c != '+' && c != '-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::todo::Priority;

    #[test]
    fn parses_todos_from_unified_diff() {
        let diff = "\
diff --git a/src/lib.rs b/src/lib.rs
index abc..def 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -10,3 +10,4 @@ fn foo() {
     let x = 1;
+    // todo: high fix this before release
     let y = 2;
";

        let todos = parse_staged_diff(diff);
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].file, "src/lib.rs");
        assert_eq!(todos[0].line, 12);
        assert_eq!(todos[0].priority, Priority::High);
    }

    #[test]
    fn ignores_removed_lines() {
        let diff = "\
diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -1 +1 @@
-// todo: high old comment
";

        assert!(parse_staged_diff(diff).is_empty());
    }

    #[test]
    fn sorts_by_priority() {
        let diff = "\
diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -0,0 +1,3 @@
+// todo: low one
+// todo: high two
+// todo: medium three
";

        let todos = parse_staged_diff(diff);
        assert_eq!(todos[0].priority, Priority::High);
        assert_eq!(todos[1].priority, Priority::Medium);
        assert_eq!(todos[2].priority, Priority::Low);
    }
}
