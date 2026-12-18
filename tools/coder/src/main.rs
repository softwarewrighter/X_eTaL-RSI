//! coder: a small local model, served by llama.cpp's llama-server,
//! writes X_eTaL functions with the pinned X_eTaL and the tests as
//! feedback, and writes itself lessons; the exchanges are recorded once
//! and replayed by experiment 28 without a model.
//!
//!   coder record --tasks FILE --primer FILE --label NAME --out DIR
//!                [--mode self|checked|compiled] [--rules FILE --from RECORD.jsonl]
//!                [--url URL] [--xetal BIN] [--attempts N] [--max-tokens N]
//!   coder check --tasks FILE [--xetal BIN] RECORD.jsonl...
//!   coder suite --tasks FILE [--xetal BIN]
//!   coder rules --rules FILE [--xetal BIN]
//!   coder table RECORD.jsonl
//!
//! `record --mode self` (the default) runs three phases: training (the
//! training tasks in order, each up to N attempts with feedback; after
//! a task with a failed attempt the model writes a lesson, and later
//! prompts carry every lesson so far), then the held-out tasks without
//! lessons (`none`), then with the lessons learned (`learned`).
//! `--mode checked` trains the same way, but a lesson is a rule with a
//! wrong and a right example, kept only if the wrong one fails with an
//! error met on the task and the right one runs (one second try after a
//! failed check); then the held-out tasks with the lessons kept
//! (`checked`). `--mode compiled` asks no lesson of the model: the
//! held-out tasks (`compiled`) carry the rules (`--rules`) for the
//! errors met in another recording's training (`--from`). `check` runs
//! every recorded program and lesson check again and fails if an
//! outcome differs; `suite` checks the tasks' references; `rules`
//! checks the rules' examples; `table` prints the replay table.

mod chat;
mod rules;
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
    /// The lesson kept (shown in later prompts).
    lesson: Option<String>,
    /// A checked lesson's examples, and its check: empty if unchecked,
    /// `kept` if it passed, else why it failed.
    #[serde(default)]
    wrong: Option<String>,
    #[serde(default)]
    right: Option<String>,
    #[serde(default)]
    verdict: String,
}

const PHASES: [&str; 5] = ["train", "none", "learned", "checked", "compiled"];

/// How lessons are made.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// The model writes a line.
    Own,
    /// The model writes a rule with examples, checked by the compiler.
    Checked,
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: coder record --tasks FILE --primer FILE --label NAME --out DIR [--mode self|checked|compiled] [--rules FILE --from RECORD.jsonl] [--url URL] [--xetal BIN] [--attempts N] [--max-tokens N]\n       coder check --tasks FILE [--xetal BIN] RECORD.jsonl...\n       coder suite --tasks FILE [--xetal BIN]\n       coder rules --rules FILE [--xetal BIN]\n       coder table RECORD.jsonl"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("record") => record(&args[1..]),
        Some("check") => check(&args[1..]),
        Some("suite") => suite(&args[1..]),
        Some("rules") => check_rules(&args[1..]),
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

/// The X_eTaL binary, made absolute: programs run in a scratch
/// directory.
fn xetal(o: &BTreeMap<String, String>) -> PathBuf {
    let p = PathBuf::from(o.get("xetal").cloned().unwrap_or("bin/xetal".into()));
    fs::canonicalize(&p).unwrap_or(p)
}

fn read_rules(o: &BTreeMap<String, String>) -> Result<Vec<rules::Rule>, String> {
    let f = need(o, "rules")?;
    rules::read(&fs::read_to_string(&f).map_err(|e| format!("{f}: {e}"))?)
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
    mode: Mode,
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
    let mode = o.get("mode").map_or("self", String::as_str);
    let (phases, given): (&[&str], Vec<String>) = match mode {
        "self" => (&PHASES[..3], Vec::new()),
        "checked" => (&[PHASES[0], PHASES[3]], Vec::new()),
        "compiled" => (&PHASES[4..], compiled(&o)?),
        m => return Err(format!("--mode {m}: self, checked or compiled")),
    };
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
        mode: if mode == "checked" {
            Mode::Checked
        } else {
            Mode::Own
        },
    };
    let mut recs = Vec::new();
    let mut lessons: Vec<String> = given;
    for &phase in phases {
        let tasks = all.iter().filter(|t| t.train == (phase == "train"));
        let held: Vec<String> = if phase == "none" {
            Vec::new()
        } else {
            lessons.clone()
        };
        for t in tasks {
            let shown = if phase == "train" {
                lessons.clone()
            } else {
                held.clone()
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
            wrong: None,
            right: None,
            verdict: String::new(),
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
        let kinds: Vec<String> = recs
            .iter()
            .filter(|r| !r.kind.is_empty())
            .map(|r| r.kind.clone())
            .collect();
        if c.mode == Mode::Checked && kinds.is_empty() {
            eprintln!(
                "{} no lesson after {}: no error to check one against",
                s.label, t.name
            );
            return Ok(recs);
        }
        let (request, tries) = match c.mode {
            Mode::Own => (chat::LESSON.to_string(), 1),
            Mode::Checked => (chat::CHECKED_LESSON.to_string(), 2),
        };
        let mut said = request;
        for _ in 0..tries {
            messages.push(serde_json::json!({"role": "user", "content": said}));
            let (reply, reasoning, finish, pt, ct, secs) = ask(s, &messages)?;
            let text = chat::lesson(&reply);
            let (wrong, right) = (chat::field(&reply, "WRONG:"), chat::field(&reply, "RIGHT:"));
            let (lesson, verdict) = match c.mode {
                Mode::Own => (text, String::new()),
                Mode::Checked => {
                    let why = verdict(
                        x,
                        dir,
                        text.as_deref(),
                        wrong.as_deref(),
                        right.as_deref(),
                        &kinds,
                    )?;
                    match (&text, &wrong, &right) {
                        (Some(l), Some(w), Some(r)) if why.is_empty() => {
                            (Some(chat::shown(l, w, r)), "kept".to_string())
                        }
                        _ => (None, why),
                    }
                }
            };
            eprintln!(
                "{} lesson after {}: {:?} {verdict}",
                s.label, t.name, lesson
            );
            let done = c.mode == Mode::Own || lesson.is_some();
            messages.push(
                serde_json::json!({"role": "assistant", "content": chat::strip_thinking(&reply)}),
            );
            recs.push(Record {
                label: s.label.clone(),
                model: s.model.clone(),
                phase: phase.into(),
                task: t.name.clone(),
                attempt: 0,
                lessons: lessons.len(),
                prompt: said.clone(),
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
                wrong,
                right,
                verdict: verdict.clone(),
            });
            if done {
                break;
            }
            said = chat::recheck(&verdict);
        }
    }
    Ok(recs)
}

/// A checked lesson's check: empty if it passes (its WRONG example
/// fails with an error met on the task, its RIGHT example runs), else
/// why not.
fn verdict(
    x: &Path,
    dir: &Path,
    text: Option<&str>,
    wrong: Option<&str>,
    right: Option<&str>,
    kinds: &[String],
) -> Result<String, String> {
    let (Some(_), Some(w), Some(r)) = (text, wrong, right) else {
        return Ok("the answer needs a LESSON:, a WRONG: and a RIGHT: line".into());
    };
    if let Some(k) = run::snippet(x, dir, r, 10)? {
        return Ok(format!("the RIGHT example fails with error[{k}]"));
    }
    Ok(match run::snippet(x, dir, w, 10)? {
        None => "the WRONG example runs without an error".into(),
        Some(k) if !kinds.contains(&k) => format!(
            "the WRONG example fails with error[{k}], not with an error met on this task ({})",
            kinds.join(", ")
        ),
        Some(_) => String::new(),
    })
}

/// The compiled lessons: the rules (--rules) for the error kinds of
/// another recording's training (--from), in the order first met.
fn compiled(o: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let rules = read_rules(o)?;
    let mut kinds: Vec<String> = Vec::new();
    for r in read_records(Path::new(&need(o, "from")?))? {
        if r.phase == "train" && r.attempt > 0 && !r.kind.is_empty() && !kinds.contains(&r.kind) {
            kinds.push(r.kind);
        }
    }
    let mut lessons = Vec::new();
    for k in &kinds {
        match rules.iter().find(|r| r.kind == *k) {
            Some(r) => lessons.push(chat::shown(&r.text, &r.wrong, &r.right)),
            None => eprintln!("coder: no rule for error[{k}]"),
        }
    }
    Ok(lessons)
}

/// Every rule's examples: the wrong one fails with the rule's kind, the
/// right one runs.
fn check_rules(args: &[String]) -> Result<(), String> {
    let (o, _) = options(args)?;
    let rules = read_rules(&o)?;
    let (x, dir) = (xetal(&o), scratch()?);
    let mut bad = Vec::new();
    for r in &rules {
        let kinds = [r.kind.clone()];
        let why = verdict(
            &x,
            &dir,
            Some(&r.text),
            Some(&r.wrong),
            Some(&r.right),
            &kinds,
        )?;
        if !why.is_empty() {
            bad.push(format!("{}: {why}", r.kind));
        }
    }
    let _ = fs::remove_dir_all(&dir);
    if !bad.is_empty() {
        return Err(bad.join("; "));
    }
    println!(
        "coder rules: {} rules, every example as it says",
        rules.len()
    );
    Ok(())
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
        let recs = read_records(Path::new(path))?;
        for r in recs.iter().filter(|r| r.attempt == 0 && r.wrong.is_some()) {
            let kinds: Vec<String> = recs
                .iter()
                .filter(|q| {
                    q.phase == r.phase && q.task == r.task && q.attempt > 0 && !q.kind.is_empty()
                })
                .map(|q| q.kind.clone())
                .collect();
            let why = verdict(
                &x,
                &dir,
                chat::lesson(&r.reply).as_deref(),
                r.wrong.as_deref(),
                r.right.as_deref(),
                &kinds,
            )?;
            n += 1;
            if why != r.verdict && !(why.is_empty() && r.verdict == "kept") {
                bad += 1;
                eprintln!(
                    "{path}: {} lesson check: recorded {:?}, now {why:?}",
                    r.task, r.verdict
                );
            }
        }
        for r in recs.iter().filter(|r| r.attempt > 0) {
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
        return Err(format!(
            "{bad} of {n} attempts and lesson checks changed outcome"
        ));
    }
    println!("coder check: {n} attempts and lesson checks, every outcome as recorded");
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
/// held-out without lessons, 3 with the lessons learned, 4 with
/// the checked lessons, 5 with the compiled ones), task (its
/// number within its phase), attempt (0 a lesson), class (a lesson: 1
/// if one was kept, 2 if one failed its check), lessons in the prompt, prompt tokens,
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
            match (&r.lesson, r.verdict.is_empty()) {
                (Some(_), _) => 1,
                (None, false) => 2,
                (None, true) => 0,
            }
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
