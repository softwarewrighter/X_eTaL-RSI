//! propose: ask a local model, served by llama.cpp's llama-server, for
//! one Workshop tool before each revision of experiment 10; record the
//! prompt, the answer, its tokens and time and the model's settings;
//! and turn the record into the table that Evolve's r_eplay replays.
//!
//!   propose record --traces FILE --label NAME [--url URL] [--loops N]
//!                  [--max-tokens N] [--temperature T] [--seed S] --out DIR
//!   propose table RECORD.jsonl        (the replay table, on stdout)
//!
//! FILE is the output of experiment 10's traces.xtl: rows of numbers,
//! the batch a revision comes before, a task, its ops, zeros after
//! them. `record` writes DIR/NAME.jsonl (a line per revision) and
//! DIR/NAME.txt (the table: a row per batch, the proposed tool's ops,
//! zeros for none). A recording is made once; experiment 10 replays it
//! without a model.

mod parse;

#[cfg(test)]
use parse::Status;
use parse::{parse_reply, OPS, TOOL_WIDTH};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

/// The batches of experiment 10 (12 batches of 3 tasks).
const BATCHES: usize = 12;

/// One revision's record.
#[derive(Serialize, Deserialize)]
struct Record {
    label: String,
    batch: usize,
    model: String,
    loops: Option<u32>,
    temperature: f64,
    seed: u64,
    max_tokens: u32,
    prompt: String,
    reply: String,
    reasoning: String,
    finish_reason: String,
    prompt_tokens: u64,
    completion_tokens: u64,
    seconds: f64,
    status: String,
    ops: Vec<u8>,
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: propose record --traces FILE --label NAME [--url URL] [--loops N] [--max-tokens N] [--temperature T] [--seed S] --out DIR\n       propose table RECORD.jsonl"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("record") => record(&args[1..]),
        Some("table") if args.len() == 2 => table(Path::new(&args[1])).map(|t| print!("{t}")),
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("propose: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The options of `record`, by name.
fn options(args: &[String]) -> Result<BTreeMap<String, String>, String> {
    let mut m = BTreeMap::new();
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let name = k
            .strip_prefix("--")
            .ok_or(format!("unexpected argument {k}"))?;
        let v = it.next().ok_or(format!("{k} needs a value"))?;
        m.insert(name.to_string(), v.clone());
    }
    Ok(m)
}

/// The traces: for each batch with a revision, its window's tasks as op
/// lists. Lines that are not all numbers (the program's captions) are
/// skipped.
pub fn read_traces(text: &str) -> BTreeMap<usize, Vec<Vec<u8>>> {
    let mut m: BTreeMap<usize, Vec<Vec<u8>>> = BTreeMap::new();
    for line in text.lines() {
        let nums: Result<Vec<i64>, _> = line.split_whitespace().map(str::parse).collect();
        let Ok(nums) = nums else { continue };
        if nums.len() < 3 {
            continue;
        }
        let ops = nums[2..]
            .iter()
            .filter(|&&x| x > 0)
            .map(|&x| x as u8)
            .collect();
        m.entry(nums[0] as usize).or_default().push(ops);
    }
    m
}

/// The prompt for one window of tasks.
pub fn prompt(tasks: &[Vec<u8>]) -> String {
    let names: Vec<&str> = OPS[..8].to_vec();
    let mut p = String::new();
    p.push_str("An agent in a workshop world does tasks with these actions:\n");
    p.push_str(&names.join(", "));
    p.push_str(".\nEach action costs one model call. A tool is a fixed sequence of 2 to 8 actions that runs as a single call.\n");
    p.push_str("The agent's last tasks, as actions:\n");
    for (n, t) in tasks.iter().enumerate() {
        let words: Vec<&str> = t.iter().map(|&op| OPS[op as usize - 1]).collect();
        p.push_str(&format!("Task {}: {}\n", n + 1, words.join(" ")));
    }
    p.push_str("Propose the one tool that would save the most calls on work like this. ");
    p.push_str("Use only go-forest, gather-wood, go-mine, gather-ore, go-workshop, make, go-store (not deliver).\n");
    p.push_str("End your answer with one line of the form:\nTOOL: action action ...\n");
    p
}

fn record(args: &[String]) -> Result<(), String> {
    let o = options(args)?;
    let get = |k: &str| o.get(k).cloned().ok_or(format!("--{k} is required"));
    let traces = fs::read_to_string(get("traces")?).map_err(|e| e.to_string())?;
    let label = get("label")?;
    let out = PathBuf::from(get("out")?);
    let url = o
        .get("url")
        .cloned()
        .unwrap_or("http://127.0.0.1:8090".into());
    let loops = o
        .get("loops")
        .map(|s| s.parse::<u32>())
        .transpose()
        .map_err(|e| e.to_string())?;
    let max_tokens: u32 = o
        .get("max-tokens")
        .map_or(Ok(4096), |s| s.parse::<u32>())
        .map_err(|e| e.to_string())?;
    let temperature: f64 = o
        .get("temperature")
        .map_or(Ok(0.0), |s| s.parse::<f64>())
        .map_err(|e| e.to_string())?;
    let seed: u64 = o
        .get("seed")
        .map_or(Ok(1), |s| s.parse::<u64>())
        .map_err(|e| e.to_string())?;
    let windows = read_traces(&traces);
    if windows.is_empty() {
        return Err("no traces read".into());
    }
    let props: serde_json::Value = ureq::get(&format!("{url}/props"))
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let model = props["model_path"].as_str().unwrap_or("?");
    let model = Path::new(model)
        .file_name()
        .map_or(model.to_string(), |f| f.to_string_lossy().into());
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let mut lines = String::new();
    for (&batch, tasks) in &windows {
        let p = prompt(tasks);
        let body = serde_json::json!({
            "messages": [{"role": "user", "content": p}],
            "temperature": temperature,
            "seed": seed,
            "max_tokens": max_tokens,
        });
        let t0 = Instant::now();
        let resp: serde_json::Value = ureq::post(&format!("{url}/v1/chat/completions"))
            .send_json(body)
            .map_err(|e| e.to_string())?
            .into_json()
            .map_err(|e| e.to_string())?;
        let seconds = t0.elapsed().as_secs_f64();
        let msg = &resp["choices"][0]["message"];
        let reply = msg["content"].as_str().unwrap_or("").to_string();
        let reasoning = msg["reasoning_content"].as_str().unwrap_or("").to_string();
        let (status, ops) = parse_reply(&reply);
        let r = Record {
            label: label.clone(),
            batch,
            model: model.clone(),
            loops,
            temperature,
            seed,
            max_tokens,
            prompt: p,
            reply,
            reasoning,
            finish_reason: resp["choices"][0]["finish_reason"]
                .as_str()
                .unwrap_or("")
                .into(),
            prompt_tokens: resp["usage"]["prompt_tokens"].as_u64().unwrap_or(0),
            completion_tokens: resp["usage"]["completion_tokens"].as_u64().unwrap_or(0),
            seconds: (seconds * 100.0).round() / 100.0,
            status: status.name().into(),
            ops,
        };
        eprintln!(
            "{label} batch {batch}: {} {:?} ({} tokens, {:.1}s)",
            r.status, r.ops, r.completion_tokens, seconds
        );
        lines.push_str(&serde_json::to_string(&r).map_err(|e| e.to_string())?);
        lines.push('\n');
    }
    let jsonl = out.join(format!("{label}.jsonl"));
    fs::write(&jsonl, lines).map_err(|e| e.to_string())?;
    fs::write(out.join(format!("{label}.txt")), table(&jsonl)?).map_err(|e| e.to_string())?;
    Ok(())
}

/// The replay table from a record: a row per batch, the tool's ops (as
/// parsed again now) then zeros, a row of zeros where there is none;
/// then a summary row per batch: status code, completion tokens, tenths
/// of a second.
fn table(jsonl: &Path) -> Result<String, String> {
    let text = fs::read_to_string(jsonl).map_err(|e| e.to_string())?;
    let mut rows = vec![[0u8; TOOL_WIDTH]; BATCHES];
    let mut meta = vec![(0u8, 0u64, 0u64); BATCHES];
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let r: Record = serde_json::from_str(line).map_err(|e| e.to_string())?;
        if r.batch == 0 || r.batch > BATCHES {
            return Err(format!("batch {} out of range", r.batch));
        }
        let (status, ops) = parse_reply(&r.reply);
        for (i, &op) in ops.iter().enumerate() {
            rows[r.batch - 1][i] = op;
        }
        meta[r.batch - 1] = (
            status.code(),
            r.completion_tokens,
            (r.seconds * 10.0).round() as u64,
        );
    }
    let mut s = String::new();
    for row in &rows {
        let w: Vec<String> = row.iter().map(u8::to_string).collect();
        s.push_str(&w.join(" "));
        s.push('\n');
    }
    for (code, tokens, tenths) in &meta {
        s.push_str(&format!("{code} {tokens} {tenths}\n"));
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traces_group_by_batch_and_skip_captions() {
        let t = "the traces:\n 2 1 1 2 0 0\n 2 2 7 8 0 0\n 3 1 1 2 3 0\n";
        let m = read_traces(t);
        assert_eq!(m.len(), 2);
        assert_eq!(m[&2], vec![vec![1, 2], vec![7, 8]]);
        assert_eq!(m[&3], vec![vec![1, 2, 3]]);
    }

    #[test]
    fn prompt_names_the_actions() {
        let p = prompt(&[vec![1, 2, 5, 6, 7, 8]]);
        assert!(p.contains("Task 1: go-forest gather-wood go-workshop make go-store deliver\n"));
        assert!(p.ends_with("TOOL: action action ...\n"));
        assert!(!p.contains("look"));
    }

    #[test]
    fn status_codes_are_distinct() {
        let all = [Status::Ok, Status::NoTool, Status::Unknown, Status::TooLong];
        let mut codes: Vec<u8> = all.iter().map(Status::code).collect();
        codes.dedup();
        assert_eq!(codes, vec![0, 1, 2, 3]);
    }
}
