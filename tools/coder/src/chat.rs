//! What the model is asked and how its answers are read.

use crate::tasks::Task;

/// The first prompt of a task: the primer, the lessons so far, the task.
pub fn prompt(primer: &str, lessons: &[String], task: &Task) -> String {
    let mut p = primer.trim_end().to_string();
    p.push_str("\n\n");
    if !lessons.is_empty() {
        p.push_str("Lessons learned on earlier tasks:\n");
        for l in lessons {
            p.push_str(&format!("- {l}\n"));
        }
        p.push('\n');
    }
    let (e, w) = &task.tests[0];
    p.push_str(&format!(
        "Write the X_eTaL function {}: {}.\nFor example, {e} should print {w}.\nAnswer with its definition only, in a ```xetal block.",
        task.name, task.say
    ));
    p
}

/// What the model is told after a failed attempt.
pub fn feedback(text: &str) -> String {
    format!("That definition failed:\n{text}\nWrite the corrected definition, in a ```xetal block.")
}

/// The request for a lesson after a task with a failed attempt.
pub const LESSON: &str = "Write one lesson for your future self, on one line beginning LESSON:, that would have avoided the mistake you made on this task. Make it a general rule about X_eTaL, not about this task.";

/// The request for a lesson the compiler can check: a rule with a
/// wrong and a right example.
pub const CHECKED_LESSON: &str = "Write one lesson for your future self that would have avoided the mistake you made on this task: a general rule about X_eTaL, not about this task. Answer with exactly three lines:\nLESSON: the rule, in one sentence\nWRONG: a short X_eTaL expression that makes the mistake (it must fail with the error you met)\nRIGHT: the same expression, corrected (it must run)";

/// What the model is told when its lesson fails the check.
pub fn recheck(why: &str) -> String {
    format!("That lesson failed its check: {why}\nWrite the three lines again: LESSON:, WRONG:, RIGHT:.")
}

/// A checked lesson as the prompts show it (a rule of rules.txt too).
pub fn shown(text: &str, wrong: &str, right: &str) -> String {
    format!("{text} Wrong: `{wrong}`. Right: `{right}`.")
}

/// The reply without a thinking block (`<think>...</think>`).
pub fn strip_thinking(reply: &str) -> &str {
    match reply.rfind("</think>") {
        Some(i) => &reply[i + 8..],
        None => reply,
    }
}

/// The code of the reply's last fenced block; with no block, the whole
/// reply (a bare definition); None if the reply is empty.
pub fn code(reply: &str) -> Option<String> {
    let r = strip_thinking(reply);
    let mut blocks = Vec::new();
    let mut cur: Option<Vec<&str>> = None;
    for line in r.lines() {
        if line.trim_start().starts_with("```") {
            match cur.take() {
                Some(b) => blocks.push(b.join("\n")),
                None => cur = Some(Vec::new()),
            }
        } else if let Some(b) = cur.as_mut() {
            b.push(line);
        }
    }
    let bare = (!r.trim().is_empty()).then(|| r.trim().to_string());
    blocks
        .into_iter()
        .rev()
        .find(|b| !b.trim().is_empty())
        .or(bare)
}

/// The lesson in a reply: the text after its last `LESSON:`, on that
/// line, without markdown emphasis; at most 300 characters.
pub fn lesson(reply: &str) -> Option<String> {
    field(reply, "LESSON:")
}

/// The text after a reply's last key (`LESSON:`, `WRONG:`, `RIGHT:`),
/// on that line, without markdown emphasis, at most 300 characters;
/// a WRONG or RIGHT example without the backticks around it.
pub fn field(reply: &str, key: &str) -> Option<String> {
    let r = strip_thinking(reply).replace("**", "");
    let i = r.rfind(key)?;
    let line = r[i + key.len()..].lines().next().unwrap_or("").trim();
    let line = if key == "LESSON:" {
        line
    } else {
        line.trim_matches('`').trim()
    };
    let l: String = line.chars().take(300).collect();
    (!l.is_empty()).then_some(l)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task() -> Task {
        Task {
            name: "u:d_ouble".into(),
            train: true,
            say: "twice each".into(),
            tests: vec![("u:d_ouble 1".into(), "2".into())],
            reference: "u:d_ouble := { x -> x * 2 }".into(),
        }
    }

    #[test]
    fn the_prompt_has_lessons_and_the_task() {
        let p = prompt("PRIMER", &["parenthesize".into()], &task());
        assert!(p.starts_with("PRIMER\n\nLessons learned"));
        assert!(p.contains("- parenthesize\n"));
        assert!(p.contains("For example, u:d_ouble 1 should print 2."));
        assert!(!prompt("PRIMER", &[], &task()).contains("Lessons"));
    }

    #[test]
    fn reads_the_last_block() {
        let r = "<think>```xetal\nno\n```</think>a\n```xetal\nu:a := 1\n```\nb\n```\nu:b := 2\n```";
        assert_eq!(code(r).as_deref(), Some("u:b := 2"));
        assert_eq!(code("u:a := 1\n").as_deref(), Some("u:a := 1"));
        assert_eq!(code("<think>x</think>\n "), None);
    }

    #[test]
    fn reads_a_lesson() {
        assert_eq!(
            lesson("x\n**LESSON:** Quote r_/'s function.\n").as_deref(),
            Some("Quote r_/'s function.")
        );
        assert_eq!(lesson("none"), None);
    }

    #[test]
    fn reads_a_checked_lesson() {
        let r = "<think>WRONG: no</think>LESSON: Use spaces.\n**WRONG:** `{ a, b -> a }`\nRIGHT: { a b -> a }\n";
        assert_eq!(field(r, "LESSON:").as_deref(), Some("Use spaces."));
        assert_eq!(field(r, "WRONG:").as_deref(), Some("{ a, b -> a }"));
        assert_eq!(field(r, "RIGHT:").as_deref(), Some("{ a b -> a }"));
        assert_eq!(
            shown("Use spaces.", "{ a, b -> a }", "{ a b -> a }"),
            "Use spaces. Wrong: `{ a, b -> a }`. Right: `{ a b -> a }`."
        );
    }
}
