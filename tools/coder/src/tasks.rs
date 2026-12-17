//! The task suite: a function to write each, its tests and a reference.

/// One task: the function's name, whether it is for training, what it
/// should do, its tests (an expression and the line it must print) and
/// a reference solution the model never sees.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub name: String,
    pub train: bool,
    pub say: String,
    pub tests: Vec<(String, String)>,
    pub reference: String,
}

/// The tasks of a suite file: blocks beginning `task NAME train|held`,
/// then `say:`, `test:` and `want:` pairs, and `ref:` lines; `#` lines
/// are comments.
pub fn read(text: &str) -> Result<Vec<Task>, String> {
    let mut tasks: Vec<Task> = Vec::new();
    let mut pending: Option<String> = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let err = |m: &str| format!("line {}: {m}", i + 1);
        if let Some(rest) = line.strip_prefix("task ") {
            let mut w = rest.split_whitespace();
            let name = w.next().ok_or(err("a task needs a name"))?.to_string();
            let train = match w.next() {
                Some("train") => true,
                Some("held") => false,
                _ => return Err(err("a task is train or held")),
            };
            tasks.push(Task {
                name,
                train,
                say: String::new(),
                tests: Vec::new(),
                reference: String::new(),
            });
            continue;
        }
        let t = tasks
            .last_mut()
            .ok_or(err("a line before the first task"))?;
        if let Some(s) = line.strip_prefix("say: ") {
            t.say = s.to_string();
        } else if let Some(s) = line.strip_prefix("test: ") {
            pending = Some(s.to_string());
        } else if let Some(s) = line.strip_prefix("want: ") {
            let e = pending.take().ok_or(err("want: without test:"))?;
            t.tests.push((e, s.to_string()));
        } else if let Some(s) = line.strip_prefix("ref: ") {
            t.reference = s.to_string();
        } else {
            return Err(err("expected say:, test:, want: or ref:"));
        }
    }
    if let Some(t) = tasks
        .iter()
        .find(|t| t.tests.is_empty() || t.reference.is_empty())
    {
        return Err(format!("task {} needs tests and a reference", t.name));
    }
    Ok(tasks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_task() {
        let t = read("# c\ntask u:d_ouble train\nsay: twice\ntest: u:d_ouble 1\nwant: 2\nref: u:d_ouble := { x -> x * 2 }\n").unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].train);
        assert_eq!(t[0].tests, vec![("u:d_ouble 1".into(), "2".into())]);
    }

    #[test]
    fn rejects_a_want_without_a_test() {
        assert!(read("task u:a_b held\nwant: 2\n").is_err());
    }
}
