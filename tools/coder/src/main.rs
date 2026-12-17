//! coder: a small local model, served by llama.cpp's llama-server,
//! writes X_eTaL functions with the pinned X_eTaL and the tests as
//! feedback, and writes itself lessons; the exchanges are recorded once
//! and replayed by experiment 28 without a model.
//!
//!   coder record --tasks FILE --primer FILE --label NAME --out DIR
//!                [--url URL] [--xetal BIN] [--attempts N] [--max-tokens N]
//!   coder check --tasks FILE [--xetal BIN] RECORD.jsonl
//!   coder suite --tasks FILE [--xetal BIN]
//!   coder table RECORD.jsonl
//!
//! `record` runs three phases: training (the training tasks in order,
//! each up to N attempts with feedback; after a task with a failed
//! attempt the model writes a lesson, and later prompts carry every
//! lesson so far), then the held-out tasks without lessons (`none`),
//! then with the lessons learned (`learned`). `check` runs every
//! recorded program again and fails if an outcome differs; `suite`
//! checks the tasks' references; `table` prints the replay table.

mod chat;
mod run;
mod tasks;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;
use tasks::Task;

/// One exchange: an attempt at a task (attempt 1 and up) or a lesson
/// written after it (attempt 0).
#[derive(Serialize, Deserialize, Clone)]
struct Record {
    label: String,
    model: String,
    phase: String,
    task: String,
    attempt: usize,
    lessons: usize,
    prompt: String,
    reply: String,
    reasoning: String,
    finish_reason: String,
    prompt_tokens: u64,
    completion_tokens: u64,
    seconds: f64,
    code: Option<String>,
    class: usize,
    kind: String,
    feedback: String,
    lesson: Option<String>,
}

const PHASES: [&str; 3] = ["train", "none", "learned"];

fn usage() -> ExitCode {
    eprintln!(
        "usage: coder record --tasks FILE --primer FILE --label NAME --out DIR [--url URL] [--xetal BIN] [--attempts N] [--max-tokens N]\n       coder check --tasks FILE [--xetal BIN] RECORD.jsonl\n       coder suite --tasks FILE [--xetal BIN]\n       coder table RECORD.jsonl"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("record") => record(&args[1..]),
        Some("check") => check(&args[1..]),
        Some("suite") => suite(&args[1..]),
        Some("table") if args.len() == 2 => table(Path::new(&args[1])).map(|t| print!("{t}")),
        _ => return usage(),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("coder: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `--key value` pairs, and the arguments that are not options.
fn options(args: &[String]) -> Result<(BTreeMap<String, String>, Vec<String>), String> {
    let mut o = BTreeMap::new();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(k) = args[i].strip_prefix("--") {
            let v = args.get(i + 1).ok_or(format!("--{k} needs a value"))?;
            o.insert(k.to_string(), v.clone());
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    Ok((o, rest))
}

fn need(o: &BTreeMap<String, String>, k: &str) -> Result<String, String> {
    o.get(k).cloned().ok_or(format!("--{k} is required"))
}

fn number(o: &BTreeMap<String, String>, k: &str, d: u64) -> Result<u64, String> {
    o.get(k)
        .map_or(Ok(d), |s| s.parse().map_err(|e| format!("--{k}: {e}")))
}

fn read_tasks(o: &BTreeMap<String, String>) -> Result<Vec<Task>, String> {
    let f = need(o, "tasks")?;
    tasks::read(&fs::read_to_string(&f).map_err(|e| format!("{f}: {e}"))?)
}

fn xetal(o: &BTreeMap<String, String>) -> PathBuf {
    PathBuf::from(o.get("xetal").cloned().unwrap_or("bin/xetal".into()))
}

/// A scratch directory for the programs run.
fn scratch() -> Result<PathBuf, String> {
    let d = std::env::temp_dir().join(format!("coder-{}", std::process::id()));
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

/// The model's settings for a session.
struct Session {
    url: String,
    max_tokens: u64,
    label: String,
    model: String,
}

/// What every task of a recording shares.
struct Ctx {
    s: Session,
    x: PathBuf,
    dir: PathBuf,
    primer: String,
    attempts: usize,
}

/// One call: (reply, reasoning, finish reason, prompt tokens, completion
/// tokens, seconds).
fn ask(
    s: &Session,
    messages: &[serde_json::Value],
) -> Result<(String, String, String, u64, u64, f64), String> {
    let body = serde_json::json!({
        "messages": messages,
        "temperature": 0.0,
        "seed": 1,
        "max_tokens": s.max_tokens,
    });
    let t0 = Instant::now();
    let resp: serde_json::Value = ureq::post(&format!("{}/v1/chat/completions", s.url))
        .send_json(body)
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let secs = (t0.elapsed().as_secs_f64() * 100.0).round() / 100.0;
    let c = &resp["choices"][0];
    let text = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
    Ok((
        text(&c["message"]["content"]),
        text(&c["message"]["reasoning_content"]),
        text(&c["finish_reason"]),
        resp["usage"]["prompt_tokens"].as_u64().unwrap_or(0),
        resp["usage"]["completion_tokens"].as_u64().unwrap_or(0),
        secs,
    ))
}

fn record(args: &[String]) -> Result<(), String> {
    let (o, _) = options(args)?;
    let all = read_tasks(&o)?;
    let primer = fs::read_to_string(need(&o, "primer")?).map_err(|e| e.to_string())?;
    let out = PathBuf::from(need(&o, "out")?);
    let url = o
        .get("url")
        .cloned()
        .unwrap_or("http://127.0.0.1:8092".into());
    let props: serde_json::Value = ureq::get(&format!("{url}/props"))
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let model = props["model_path"].as_str().unwrap_or("?");
    let model = Path::new(model)
        .file_name()
        .map_or(model.into(), |f| f.to_string_lossy().into());
    let s = Session {
        url,
        max_tokens: number(&o, "max-tokens", 8192)?,
        label: need(&o, "label")?,
        model,
    };
    let attempts = number(&o, "attempts", 3)? as usize;
    let (x, dir) = (xetal(&o), scratch()?);
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let jsonl = out.join(format!("{}.jsonl", s.label));
    let label = s.label.clone();
    let c = Ctx {
        s,
        x,
        dir,
        primer,
        attempts,
    };
    let mut recs = Vec::new();
    let mut lessons: Vec<String> = Vec::new();
    for phase in PHASES {
        let tasks = all.iter().filter(|t| t.train == (phase == "train"));
        let given: Vec<String> = if phase == "none" {
            Vec::new()
        } else {
            lessons.clone()
        };
        for t in tasks {
            let shown = if phase == "train" {
                lessons.clone()
            } else {
                given.clone()
            };
            let r = task(&c, phase, t, &shown)?;
            for rec in &r {
                if let Some(l) = &rec.lesson {
                    if !lessons.contains(l) {
                        lessons.push(l.clone());
                    }
                }
            }
            recs.extend(r);
            let lines: Result<Vec<String>, _> = recs.iter().map(serde_json::to_string).collect();
            fs::write(&jsonl, lines.map_err(|e| e.to_string())?.join("\n") + "\n")
                .map_err(|e| e.to_string())?;
        }
    }
    let _ = fs::remove_dir_all(&c.dir);
    fs::write(out.join(format!("{label}.txt")), table(&jsonl)?).map_err(|e| e.to_string())
}

/// A task's attempts, each after the last one's feedback, and in
/// training a lesson if an attempt failed.
fn task(c: &Ctx, phase: &str, t: &Task, lessons: &[String]) -> Result<Vec<Record>, String> {
    let (s, x, dir, primer, attempts) = (
        &c.s,
        c.x.as_path(),
        c.dir.as_path(),
        c.primer.as_str(),
        c.attempts,
    );
    let first = chat::prompt(primer, lessons, t);
    let mut messages = vec![serde_json::json!({"role": "user", "content": first})];
    let mut recs = Vec::new();
    for a in 1..=attempts {
        let said = messages
            .last()
            .and_then(|m| m["content"].as_str())
            .unwrap_or("")
            .to_string();
        let (reply, reasoning, finish, pt, ct, secs) = ask(s, &messages)?;
        let code = chat::code(&reply);
        let oc = run::check(x, dir, code.as_deref(), t, 10);
        eprintln!(
            "{} {phase} {} attempt {a}: {} {} ({ct} tokens, {secs:.0}s)",
            s.label,
            t.name,
            run::CLASSES[oc.class],
            oc.kind
        );
        recs.push(Record {
            label: s.label.clone(),
            model: s.model.clone(),
            phase: phase.into(),
            task: t.name.clone(),
            attempt: a,
            lessons: lessons.len(),
            prompt: said,
            reply: reply.clone(),
            reasoning,
            finish_reason: finish,
            prompt_tokens: pt,
            completion_tokens: ct,
            seconds: secs,
            code,
            class: oc.class,
            kind: oc.kind.clone(),
            feedback: oc.feedback.clone(),
            lesson: None,
        });
        if oc.class == 0 {
            break;
        }
        messages.push(
            serde_json::json!({"role": "assistant", "content": chat::strip_thinking(&reply)}),
        );
        messages.push(serde_json::json!({"role": "user", "content": chat::feedback(&oc.feedback)}));
    }
    if phase == "train" && recs.iter().any(|r| r.class != 0) {
        if recs.last().is_some_and(|r| r.class == 0) {
            messages.push(serde_json::json!({"role": "assistant", "content": chat::strip_thinking(&recs.last().unwrap().reply)}));
        } else {
            messages.pop();
        }
        messages.push(serde_json::json!({"role": "user", "content": chat::LESSON}));
        let (reply, reasoning, finish, pt, ct, secs) = ask(s, &messages)?;
        let lesson = chat::lesson(&reply);
        eprintln!("{} lesson after {}: {:?}", s.label, t.name, lesson);
        recs.push(Record {
            label: s.label.clone(),
            model: s.model.clone(),
            phase: phase.into(),
            task: t.name.clone(),
            attempt: 0,
            lessons: lessons.len(),
            prompt: chat::LESSON.into(),
            reply,
            reasoning,
            finish_reason: finish,
            prompt_tokens: pt,
            completion_tokens: ct,
            seconds: secs,
            code: None,
            class: 0,
            kind: String::new(),
            feedback: String::new(),
            lesson,
        });
    }
    Ok(recs)
}

fn read_records(path: &Path) -> Result<Vec<Record>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect()
}

/// Every recorded attempt's program run again: its outcome must be the
/// one recorded.
fn check(args: &[String]) -> Result<(), String> {
    let (o, rest) = options(args)?;
    let all = read_tasks(&o)?;
    let (x, dir) = (xetal(&o), scratch()?);
    let mut bad = 0;
    let mut n = 0;
    for path in &rest {
        for r in read_records(Path::new(path))?
            .iter()
            .filter(|r| r.attempt > 0)
        {
            let t = all
                .iter()
                .find(|t| t.name == r.task)
                .ok_or(format!("no task {}", r.task))?;
            let oc = run::check(&x, &dir, r.code.as_deref(), t, 10);
            n += 1;
            if oc.class != r.class || oc.kind != r.kind {
                bad += 1;
                eprintln!(
                    "{path}: {} {} attempt {}: recorded {} {}, now {} {}",
                    r.phase,
                    r.task,
                    r.attempt,
                    run::CLASSES[r.class],
                    r.kind,
                    run::CLASSES[oc.class],
                    oc.kind
                );
            }
        }
    }
    let _ = fs::remove_dir_all(&dir);
    if bad > 0 {
        return Err(format!("{bad} of {n} attempts changed outcome"));
    }
    println!("coder check: {n} attempts, every outcome as recorded");
    Ok(())
}

/// Every task's reference passes its tests.
fn suite(args: &[String]) -> Result<(), String> {
    let (o, _) = options(args)?;
    let all = read_tasks(&o)?;
    let (x, dir) = (xetal(&o), scratch()?);
    let failed: Vec<String> = all
        .iter()
        .filter(|t| run::check(&x, &dir, Some(&t.reference), t, 10).class != 0)
        .map(|t| t.name.clone())
        .collect();
    let _ = fs::remove_dir_all(&dir);
    if !failed.is_empty() {
        return Err(format!("references failing: {}", failed.join(" ")));
    }
    println!("coder suite: {} tasks, every reference passes", all.len());
    Ok(())
}

/// The replay table: a row per exchange, in order: phase (1 train, 2
/// held-out without lessons, 3 with the lessons learned), task (its
/// number within its phase), attempt (0 a lesson), class (a lesson: 1
/// if one was written), lessons in the prompt, prompt tokens,
/// completion tokens, tenths of a second.
fn table(jsonl: &Path) -> Result<String, String> {
    let recs = read_records(jsonl)?;
    let mut out = String::new();
    let mut order: Vec<(String, String)> = Vec::new();
    for r in &recs {
        let ph = PHASES
            .iter()
            .position(|p| *p == r.phase)
            .ok_or(format!("phase {}", r.phase))?
            + 1;
        if !order.contains(&(r.phase.clone(), r.task.clone())) {
            order.push((r.phase.clone(), r.task.clone()));
        }
        let ti = order
            .iter()
            .filter(|(p, _)| *p == r.phase)
            .position(|(_, t)| *t == r.task)
            .unwrap_or(0)
            + 1;
        let class = if r.attempt == 0 {
            usize::from(r.lesson.is_some())
        } else {
            r.class
        };
        out.push_str(&format!(
            "{ph} {ti} {} {class} {} {} {} {}\n",
            r.attempt,
            r.lessons,
            r.prompt_tokens,
            r.completion_tokens,
            (r.seconds * 10.0).round() as u64
        ));
    }
    Ok(out)
}
