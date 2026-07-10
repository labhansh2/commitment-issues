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
            continue;
        }

        if let Some(added) = raw_line.strip_prefix('+') {
            if raw_line.starts_with("+++") {
                continue;
            }

            if let Some(file) = &current_file {
                if let Some((priority, task)) = find_in_line(added) {
                    todos.push(Todo {
                        file: file.clone(),
                        line: current_line,
                        priority,
                        task,
                    });
                }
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
    // When new_count is 1, git may omit it: @@ -2,0 +3 @@
    let plus_part = header.split('+').nth(1)?;
    let range = plus_part.split_whitespace().next()?.trim();
    let new_start = range.split(',').next()?.trim();
    new_start.parse().ok()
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
 fn foo() {
     let x = 1;
+    // todo: high: fix this before release
     let y = 2;
";

        let todos = parse_staged_diff(diff);
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].file, "src/lib.rs");
        assert_eq!(todos[0].line, 12);
        assert_eq!(todos[0].priority, Some(Priority::High));
        assert_eq!(todos[0].task, "fix this before release");
    }

    #[test]
    fn parses_single_line_insertion_hunk() {
        let diff = "\
diff --git a/src/lib.rs b/src/lib.rs
index abc..def 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -2,0 +3 @@ fn foo() {
+    // todo: high: fix this before release
";

        let todos = parse_staged_diff(diff);
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].line, 3);
    }

    #[test]
    fn ignores_removed_lines() {
        let diff = "\
diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -1 +1 @@
-// todo: high: old comment
";

        assert!(parse_staged_diff(diff).is_empty());
    }

    #[test]
    fn parses_plain_todo_without_priority() {
        let diff = "\
diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -0,0 +1 @@
+// todo: add unit tests
";

        let todos = parse_staged_diff(diff);
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].priority, None);
        assert_eq!(todos[0].task, "add unit tests");
    }

    #[test]
    fn sorts_by_priority() {
        let diff = "\
diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -0,0 +1,3 @@
+// todo: low: one
+// todo: high: two
+// todo: medium: three
";

        let todos = parse_staged_diff(diff);
        assert_eq!(todos[0].priority, Some(Priority::High));
        assert_eq!(todos[0].task, "two");
        assert_eq!(todos[1].priority, Some(Priority::Medium));
        assert_eq!(todos[2].priority, Some(Priority::Low));
    }
}
