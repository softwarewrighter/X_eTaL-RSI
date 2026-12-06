//! The page's model: the recordings (built in), the X_eTaL program
//! written from the reader's choice (which the page shows, decorated,
//! and runs in the browser), and what it prints read back.

use microscope::run;
use serde::Deserialize;

/// The number of batches.
pub const N: usize = 12;

/// The widest tool the replay table holds.
pub const WIDTH: usize = 8;

/// One recorded answer, as tools/propose wrote it (fields the page uses).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Answer {
    pub batch: usize,
    pub reply: String,
    pub finish_reason: String,
    pub completion_tokens: i64,
    pub seconds: f64,
    pub status: String,
    pub ops: Vec<u8>,
}

/// A recording: its label, what it is, and its answers by batch.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub label: &'static str,
    pub title: &'static str,
    pub answers: Vec<Answer>,
}

/// The recordings, label, title and the JSON lines of the exchange.
const RECORDINGS: [(&str, &str, &str); 11] = [
    ("ouro14-l1", "Ouro-1.4B-Thinking, 1 loop", include_str!("../../rec/ouro14-l1.jsonl")),
    ("ouro14-l2", "Ouro-1.4B-Thinking, 2 loops", include_str!("../../rec/ouro14-l2.jsonl")),
    ("ouro14-l4", "Ouro-1.4B-Thinking, 4 loops", include_str!("../../rec/ouro14-l4.jsonl")),
    ("ouro26-l2", "Ouro-2.6B-Thinking, 2 loops", include_str!("../../rec/ouro26-l2.jsonl")),
    ("ouro26-l4", "Ouro-2.6B-Thinking, 4 loops", include_str!("../../rec/ouro26-l4.jsonl")),
    ("qwen3-17", "Qwen3-1.7B (the stock control)", include_str!("../../rec/qwen3-17.jsonl")),
    ("ouro14-l2-t06", "Ouro-1.4B-Thinking, 2 loops, sampled", include_str!("../../rec/ouro14-l2-t06.jsonl")),
    ("ouro14-l4-t06", "Ouro-1.4B-Thinking, 4 loops, sampled", include_str!("../../rec/ouro14-l4-t06.jsonl")),
    ("ouro26-l2-t06", "Ouro-2.6B-Thinking, 2 loops, sampled", include_str!("../../rec/ouro26-l2-t06.jsonl")),
    ("ouro26-l4-t06", "Ouro-2.6B-Thinking, 4 loops, sampled", include_str!("../../rec/ouro26-l4-t06.jsonl")),
    ("qwen3-17-t06", "Qwen3-1.7B, sampled", include_str!("../../rec/qwen3-17-t06.jsonl")),
];

/// Every recording, parsed.
pub fn recordings() -> Vec<Recording> {
    RECORDINGS
        .iter()
        .map(|(label, title, text)| Recording {
            label,
            title,
            answers: text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| serde_json::from_str(l).expect("a recorded answer"))
                .collect(),
        })
        .collect()
}

impl Recording {
    /// The replay table: a row per batch, the tool's ops then zeros.
    pub fn table(&self) -> Vec<[u8; WIDTH]> {
        let mut rows = vec![[0u8; WIDTH]; N];
        for a in &self.answers {
            for (i, &op) in a.ops.iter().take(WIDTH).enumerate() {
                rows[a.batch - 1][i] = op;
            }
        }
        rows
    }

    /// Answers that named a tool the table could hold.
    pub fn usable(&self) -> usize {
        self.answers.iter().filter(|a| a.status == "ok").count()
    }
}

/// What the reader sets: the recording (an index) and how many of the
/// Guardian's layers are checked (1: it builds, Exo's default; 6: all).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub model: usize,
    pub layers: i64,
}

/// Ouro-2.6B at 4 loops, every layer checked.
pub const DEFAULT: Params = Params { model: 4, layers: 6 };

/// The work: experiment 03's twelve batches of three tasks (q w r).
pub const WORK: &str = "2 1 1 3 1 1 1 1 1 4 1 1 2 1 1 3 1 1 3 1 1 1 1 1 2 1 1 2 1 1 4 1 1 3 1 1 2 2 1 3 2 1 1 2 1 4 2 1 2 2 1 3 2 1 2 2 1 1 2 1 3 2 1 3 2 1 2 2 1 4 2 1 3 1 2 2 1 2 1 1 2 4 1 2 2 1 2 3 1 2 2 1 2 1 1 2 3 1 2 2 1 2 3 1 2 4 1 2";

/// One arm's tokens in all.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Totals {
    pub production: i64,
    pub writing: i64,
    pub review: i64,
}

impl Totals {
    pub fn all(&self) -> i64 {
        self.production + self.writing + self.review
    }
}

/// What the program printed.
#[derive(Clone, Debug, PartialEq)]
pub struct Results {
    /// Every token each batch spent: fixed, synth, the model.
    pub per_batch: Vec<Vec<i64>>,
    /// The verdict before each batch (-1 none, 0 accepted, else the
    /// layer that failed): synth, the model.
    pub synth: Vec<i64>,
    pub model: Vec<i64>,
    /// Fixed, synth, the model.
    pub totals: Vec<Totals>,
}

/// The program for `p`: what the page runs and shows.
pub fn program(p: &Params) -> String {
    let rec = &recordings()[p.model];
    let rows: Vec<String> = rec.table().iter().map(|r| r.iter().map(u8::to_string).collect::<Vec<_>>().join(" ")).collect();
    let layers = p.layers;
    format!(
        r#"## Experiment 10 on this page: the tools {title} proposed, recorded
## once and replayed, beside the fixed harness and the synthesizer. The
## proposals are real model output; the world, its expert doing the work
## and the prices (a model call 500 tokens, a schema 20, writing a tool
## 1500) are the deterministic simulation's.
"po:" u_se< "Policy"
"ev:" u_se< "Evolve"
batches := 12 3 3 r_eshape {WORK}
## (suite, allowed ops, most tools, call, per tool, write a tool, layers)
g := (3 3 r_eshape 2 1 1 2 2 1 2 1 2, 1 2 3 4 5 6 7, 6, 500, 20, 1500, {layers})
start := (po:n_one 8, 60)
## The tool proposed before each batch (op codes; a row of zeros: none).
P := 12 8 r_eshape {p}
## One tool from the last 6 tasks before every batch (period 0: never).
(hf, jf, rf) := g ev:e_volve (2 8 1 6 0, start, batches)
(hs, js, rs) := g ev:e_volve (2 8 1 6 1, start, batches)
(hm, jm, rm) := g ev:r_eplay (2 8 1 6 1, start, batches, P)
## Each batch's tokens: production, writing, review.
u:b_atch := {{ rep -> '+ r_/_2 4 5 6 s_elect_2 rep }}
(u:b_atch rf) c_at (u:b_atch rs) c_at u:b_atch rm
1 s_elect_2 rs
1 s_elect_2 rm
(ev:t_okens rf) c_at (ev:t_okens rs) c_at ev:t_okens rm
"#,
        title = rec.title,
        p = rows.join("  "),
    )
}

/// Run the program for `p` and read what it printed.
pub fn results(p: &Params) -> Result<Results, String> {
    let out = run::output(&program(p), 4)?;
    let num = |i: usize, n: usize| run::numbers::<i64>(&out[i], n);
    let all = num(0, 3 * N)?;
    let t = num(3, 9)?;
    Ok(Results {
        per_batch: all.chunks(N).map(|c| c.to_vec()).collect(),
        synth: num(1, N)?,
        model: num(2, N)?,
        totals: t.chunks(3).map(|c| Totals { production: c[0], writing: c[1], review: c[2] }).collect(),
    })
}

/// A tool's ops by name.
pub fn tool_name(ops: &[u8]) -> String {
    const NAMES: [&str; 10] = ["", "forest", "wood", "mine", "ore", "workshop", "make", "store", "deliver", "look"];
    ops.iter().filter(|&&o| o != 0).map(|&o| NAMES[o as usize]).collect::<Vec<_>>().join(" > ")
}

/// The recipe of the work a revision before batch `b` learns from (its
/// window: the last two batches).
pub fn window_recipe(b: usize) -> &'static str {
    match b {
        2..=5 => "1 wood, 1 ore",
        6 => "1 of each, then 2 wood",
        7..=9 => "2 wood",
        10 => "2 wood, then 2 ore",
        _ => "2 ore",
    }
}

/// The last `n` characters of a reply (its answer, after the thinking),
/// cut at a line where it can be.
pub fn tail(reply: &str, n: usize) -> String {
    let t = reply.trim_end();
    if t.chars().count() <= n {
        return t.trim_start().to_string();
    }
    let start: String = t.chars().rev().take(n).collect::<Vec<_>>().into_iter().rev().collect();
    match start.find('\n') {
        Some(i) if i < n / 2 => start[i + 1..].to_string(),
        _ => format!("...{start}"),
    }
}
