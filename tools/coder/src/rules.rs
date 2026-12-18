//! The compiled lessons: what each X_eTaL error means, as a rule with a
//! wrong and a right example (experiments/28-xetal-coding/rules.txt).

/// A rule for an error kind.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub kind: String,
    pub text: String,
    pub wrong: String,
    pub right: String,
}

/// Reads rules: `rule KIND`, then `text:`, `wrong:` and `right:` lines;
/// `#` lines are comments.
pub fn read(text: &str) -> Result<Vec<Rule>, String> {
    let mut rules: Vec<Rule> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(k) = line.strip_prefix("rule ") {
            rules.push(Rule {
                kind: k.trim().into(),
                text: String::new(),
                wrong: String::new(),
                right: String::new(),
            });
            continue;
        }
        let r = rules
            .last_mut()
            .ok_or(format!("line {}: before any rule", n + 1))?;
        let (key, v) = line
            .split_once(": ")
            .ok_or(format!("line {}: {line}", n + 1))?;
        match key {
            "text" => r.text = v.into(),
            "wrong" => r.wrong = v.into(),
            "right" => r.right = v.into(),
            _ => return Err(format!("line {}: unknown key {key}", n + 1)),
        }
    }
    match rules
        .iter()
        .find(|r| r.text.is_empty() || r.wrong.is_empty() || r.right.is_empty())
    {
        Some(r) => Err(format!("rule {} is incomplete", r.kind)),
        None => Ok(rules),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rules() {
        let r = read(
            "# c\nrule bad-lambda\ntext: Spaces.\nwrong: { a, b -> a }\nright: { a b -> a }\n",
        )
        .unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].kind, "bad-lambda");
        assert_eq!(r[0].wrong, "{ a, b -> a }");
        assert!(read("rule x\ntext: t\n").is_err());
        assert!(read("text: t\n").is_err());
    }
}
