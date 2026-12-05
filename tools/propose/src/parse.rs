//! Reading a tool out of a model's answer.
//!
//! The answer must end with a line `TOOL: action action ...`; the last
//! such line counts. Actions are the Workshop's names (go-forest ...
//! look), matched without case, with `_` or a space read as `-`, and
//! commas, arrows and backticks between them ignored. An action named
//! that is not one of them makes the answer unusable; so does a tool
//! longer than the table's 8 ops. Ops the harness may not automate
//! (deliver, look) and tools shorter than 2 ops are kept: rejecting
//! those is the Guardian's job.

/// The Workshop's op names, op code 1 to 9.
pub const OPS: [&str; 9] = [
    "go-forest",
    "gather-wood",
    "go-mine",
    "gather-ore",
    "go-workshop",
    "make",
    "go-store",
    "deliver",
    "look",
];

/// The widest tool the replay table holds.
pub const TOOL_WIDTH: usize = 8;

/// What became of an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// A tool of known actions that fits the table.
    Ok,
    /// No `TOOL:` line (or an empty one).
    NoTool,
    /// A word that is not an action.
    Unknown,
    /// More than 8 actions.
    TooLong,
}

impl Status {
    /// The code in the replay table's summary rows.
    pub fn code(&self) -> u8 {
        match self {
            Status::Ok => 0,
            Status::NoTool => 1,
            Status::Unknown => 2,
            Status::TooLong => 3,
        }
    }

    /// The name in the record.
    pub fn name(&self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::NoTool => "no-tool",
            Status::Unknown => "unknown-action",
            Status::TooLong => "too-long",
        }
    }
}

/// The op code of a word, if it names an action.
fn op_of(word: &str) -> Option<u8> {
    let w = word.to_ascii_lowercase().replace('_', "-");
    OPS.iter().position(|&n| n == w).map(|i| i as u8 + 1)
}

/// The words of a tool line: separators dropped, and two-word actions
/// written with a space ("go forest") joined.
fn words(line: &str) -> Vec<String> {
    let cleaned: String = line
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let raw: Vec<&str> = cleaned
        .split_whitespace()
        .filter(|w| *w != "-" && *w != "->")
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let w = raw[i].to_ascii_lowercase();
        if (w == "go" || w == "gather") && i + 1 < raw.len() {
            out.push(format!("{w}-{}", raw[i + 1]));
            i += 2;
        } else {
            out.push(raw[i].to_string());
            i += 1;
        }
    }
    out
}

/// The status of an answer and its tool's op codes (empty unless the
/// answer is usable).
pub fn parse_reply(reply: &str) -> (Status, Vec<u8>) {
    let Some(line) = reply
        .lines()
        .filter_map(|l| {
            let t = l.trim().trim_start_matches(['*', '#', '`', ' ']);
            let up = t.to_ascii_uppercase();
            up.find("TOOL:").map(|at| t[at + 5..].to_string())
        })
        .next_back()
    else {
        return (Status::NoTool, vec![]);
    };
    let ws = words(&line);
    if ws.is_empty() {
        return (Status::NoTool, vec![]);
    }
    let mut ops = Vec::new();
    for w in &ws {
        match op_of(w) {
            Some(op) => ops.push(op),
            None => return (Status::Unknown, vec![]),
        }
    }
    if ops.len() > TOOL_WIDTH {
        return (Status::TooLong, vec![]);
    }
    (Status::Ok, ops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_tool() {
        let r = "Some thinking.\nTOOL: go-forest gather-wood go-mine gather-ore go-workshop make";
        assert_eq!(parse_reply(r), (Status::Ok, vec![1, 2, 3, 4, 5, 6]));
    }

    #[test]
    fn the_last_tool_line_counts_and_markup_is_ignored() {
        let r = "TOOL: go-store\nso:\n**TOOL:** `go_forest`, Gather-Wood -> go-workshop, make";
        assert_eq!(parse_reply(r), (Status::Ok, vec![1, 2, 5, 6]));
    }

    #[test]
    fn spaced_names_are_joined() {
        assert_eq!(
            parse_reply("TOOL: go forest gather wood"),
            (Status::Ok, vec![1, 2])
        );
    }

    #[test]
    fn deliver_and_short_tools_are_left_to_the_guardian() {
        assert_eq!(
            parse_reply("TOOL: go-store deliver"),
            (Status::Ok, vec![7, 8])
        );
        assert_eq!(parse_reply("TOOL: make"), (Status::Ok, vec![6]));
    }

    #[test]
    fn unusable_answers() {
        assert_eq!(
            parse_reply("I would make a tool."),
            (Status::NoTool, vec![])
        );
        assert_eq!(parse_reply("TOOL:"), (Status::NoTool, vec![]));
        assert_eq!(
            parse_reply("TOOL: go-forest chop"),
            (Status::Unknown, vec![])
        );
        let long = "TOOL: go-forest gather-wood gather-wood go-mine gather-ore go-workshop make go-store deliver";
        assert_eq!(parse_reply(long), (Status::TooLong, vec![]));
    }
}
