//! Running a program under the pinned X_eTaL and classing the outcome.

use crate::tasks::Task;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The classes of outcome, by number (the replay table's codes).
pub const CLASSES: [&str; 11] = [
    "pass",
    "no-program",
    "wrong-answer",
    "adjacent-values",
    "syntax",
    "unknown-name",
    "type",
    "rebind",
    "symbol-needs-left",
    "other-error",
    "timeout",
];

/// An attempt's outcome: its class, the error's kind as X_eTaL names it
/// (empty if none) and the feedback the model is given.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub class: usize,
    pub kind: String,
    pub feedback: String,
}

/// The program run for a task: the code, then each test's expression.
pub fn program(code: &str, task: &Task) -> String {
    let mut p = code.trim_end().to_string();
    for (e, _) in &task.tests {
        p.push('\n');
        p.push_str(e);
    }
    p.push('\n');
    p
}

/// The class of an X_eTaL error kind.
pub fn class_of(kind: &str) -> usize {
    match kind {
        "adjacent-values" => 3,
        "unexpected-token" | "unexpected-char" | "unexpected-end" | "unclosed" | "bad-string"
        | "bad-label" | "bad-lambda" | "bad-train" | "bad-namespace" => 4,
        "undefined-name" | "unknown-name" | "unknown-builtin" | "not-exported" => 5,
        "type-mismatch" | "infinite-type" => 6,
        "rebind" => 7,
        "symbol-needs-left" => 8,
        _ => 9,
    }
}

/// The first error's kind in stderr (`error[kind]: ...`).
pub fn error_kind(stderr: &str) -> Option<String> {
    let i = stderr.find("error[")?;
    let rest = &stderr[i + 6..];
    Some(rest[..rest.find(']')?].to_string())
}

/// Runs code against a task's tests with the X_eTaL binary xetal, in
/// directory dir, for at most secs seconds.
pub fn check(xetal: &Path, dir: &Path, code: Option<&str>, task: &Task, secs: u64) -> Outcome {
    let Some(code) = code else {
        return Outcome {
            class: 1,
            kind: String::new(),
            feedback:
                "The reply was empty (the answer did not fit): answer with the definition only."
                    .into(),
        };
    };
    if let Err(e) = fs::write(dir.join("attempt.xtl"), program(code, task)) {
        return fail(9, "io", &e.to_string());
    }
    let (out, err, timed_out) = match run(xetal, dir, "attempt.xtl", secs) {
        Ok(r) => r,
        Err(e) => return fail(9, "io", &e),
    };
    if timed_out {
        return fail(
            10,
            "timeout",
            &format!("The program ran longer than {secs} seconds."),
        );
    }
    if let Some(kind) = error_kind(&err) {
        let shown: Vec<&str> = err.lines().take(6).collect();
        return fail(class_of(&kind), &kind, &shown.join("\n"));
    }
    let got: Vec<&str> = out.lines().collect();
    let want: Vec<&str> = task.tests.iter().map(|(_, w)| w.as_str()).collect();
    if got == want {
        return Outcome {
            class: 0,
            kind: String::new(),
            feedback: String::new(),
        };
    }
    let mut fb = String::new();
    for (i, (e, w)) in task.tests.iter().enumerate() {
        let g = got.get(i).copied().unwrap_or("(nothing)");
        if g != w {
            fb.push_str(&format!(
                "The test `{e}` printed `{g}`; it should print `{w}`.\n"
            ));
        }
    }
    if got.len() > want.len() {
        fb.push_str("The program printed more lines than the tests: define the function only.\n");
    }
    Outcome {
        class: 2,
        kind: String::new(),
        feedback: fb.trim_end().into(),
    }
}

fn fail(class: usize, kind: &str, feedback: &str) -> Outcome {
    Outcome {
        class,
        kind: kind.into(),
        feedback: feedback.into(),
    }
}

/// Runs a snippet of X_eTaL on its own: the kind of its first error
/// (`timeout` if it ran longer than secs), or None if it ran.
pub fn snippet(xetal: &Path, dir: &Path, code: &str, secs: u64) -> Result<Option<String>, String> {
    fs::write(dir.join("snippet.xtl"), format!("{code}\n")).map_err(|e| e.to_string())?;
    let (_, err, timed_out) = run(xetal, dir, "snippet.xtl", secs)?;
    Ok(if timed_out {
        Some("timeout".into())
    } else {
        error_kind(&err)
    })
}

/// Runs xetal on a file in directory dir, named relative to it, so that
/// its errors name the file alone: (stdout, stderr, timed out).
fn run(xetal: &Path, dir: &Path, file: &str, secs: u64) -> Result<(String, String, bool), String> {
    let mut child = Command::new(xetal)
        .arg(file)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", xetal.display()))?;
    let t0 = Instant::now();
    let timed_out = loop {
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            break false;
        }
        if t0.elapsed() > Duration::from_secs(secs) {
            let _ = child.kill();
            let _ = child.wait();
            break true;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let mut out = String::new();
    let mut err = String::new();
    if let Some(mut s) = child.stdout.take() {
        s.read_to_string(&mut out).map_err(|e| e.to_string())?;
    }
    if let Some(mut s) = child.stderr.take() {
        s.read_to_string(&mut err).map_err(|e| e.to_string())?;
    }
    Ok((out, err, timed_out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_error_kind() {
        assert_eq!(
            error_kind("error[adjacent-values]: two values").as_deref(),
            Some("adjacent-values")
        );
        assert_eq!(error_kind("fine"), None);
    }

    #[test]
    fn classes_are_numbered() {
        assert_eq!(CLASSES[class_of("rebind")], "rebind");
        assert_eq!(CLASSES[class_of("type-mismatch")], "type");
        assert_eq!(CLASSES[class_of("shape-mismatch")], "other-error");
        assert_eq!(CLASSES[class_of("symbol-needs-left")], "symbol-needs-left");
    }
}
