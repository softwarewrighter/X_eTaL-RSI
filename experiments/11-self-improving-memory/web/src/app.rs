//! The page: the settings, the cumulative tokens of five arms on the
//! target, their totals, the record (inherited attempts lit when they
//! decided a recall), the full arm batch by batch, where the experiment
//! comes from, and the X_eTaL program, drawn decorated.

use microscope::{chrome, source};
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::micro::{problem_name, program, recalled, results, tool_name, Params, Results, DEFAULT, N, PRICES};

#[derive(Clone, PartialEq)]
struct State {
    params: Params,
    results: Option<Results>,
    notice: Option<String>,
}

impl State {
    fn with(params: Params, last: Option<Results>) -> State {
        match results(&params) {
            Ok(r) => State { params, results: Some(r), notice: None },
            Err(e) => State { params, results: last, notice: Some(format!("X_eTaL stopped: {e}")) },
        }
    }
}

const COLORS: [&str; 5] = ["#7a7a7a", "#c0792f", "#9a5fc0", "#2f6fd0", "#2f9e6f"];
const ARMS: [&str; 5] = ["fixed: never revised", "cold: no tools, no record", "transfer: the source's tool", "full record", "full record, blind to context"];
const RECIPES: [&str; 4] = ["2 wood", "1 wood, 1 ore", "2 of each (new)", "2 ore"];

/// A labeled slider; `show` writes its value. The page recomputes on
/// release.
fn slider(label: &str, value: i64, (lo, hi, step): (i64, i64, i64), show: String, set: Callback<i64>) -> Html {
    let onchange = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlInputElement>().value().parse().unwrap_or(lo);
        set.emit(v);
    });
    html! {
        <label class="slider">
            <span class="name">{ label }</span>
            <input type="range" min={lo.to_string()} max={hi.to_string()} step={step.to_string()} value={value.to_string()} {onchange} />
            <span class="value">{ show }</span>
        </label>
    }
}

/// Cumulative tokens by target batch, a line per arm, the recipe shifts
/// dashed.
fn chart(r: &Results) -> Html {
    let (w, h, pad) = (640.0, 300.0, 44.0);
    let sums: Vec<Vec<i64>> = r.per_batch.iter().map(|v| v.iter().scan(0, |s, x| { *s += x; Some(*s) }).collect()).collect();
    let top = sums.iter().flatten().copied().max().unwrap_or(1).max(1) as f64;
    let x = |t: f64| pad + (w - 2.0 * pad) * t / N as f64;
    let y = |v: f64| h - pad - (h - 2.0 * pad) * v / top;
    let line = |vals: &[i64], color: &str, dash: bool| {
        let pts: Vec<String> = std::iter::once((0.0, 0.0))
            .chain(vals.iter().enumerate().map(|(i, v)| ((i + 1) as f64, *v as f64)))
            .map(|(t, v)| format!("{:.1},{:.1}", x(t), y(v)))
            .collect();
        let dash = if dash { "6 3" } else { "" };
        html! { <polyline points={pts.join(" ")} fill="none" stroke={color.to_string()} stroke-width="2.5" stroke-dasharray={dash} /> }
    };
    let shift = |b: usize| {
        let bx = x(b as f64);
        html! { <line x1={bx.to_string()} y1={pad.to_string()} x2={bx.to_string()} y2={(h - pad).to_string()} stroke="#999" stroke-dasharray="4 4" /> }
    };
    html! {
        <svg class="chart" viewBox={format!("0 0 {w} {h}")} role="img" aria-label="cumulative tokens by batch">
            <line x1={pad.to_string()} y1={(h - pad).to_string()} x2={(w - pad).to_string()} y2={(h - pad).to_string()} stroke="#888" />
            <line x1={pad.to_string()} y1={pad.to_string()} x2={pad.to_string()} y2={(h - pad).to_string()} stroke="#888" />
            <text x={pad.to_string()} y={(pad - 8.0).to_string()} class="axis">{ format!("{} tokens", top as i64) }</text>
            <text x={(w - pad).to_string()} y={(h - pad + 18.0).to_string()} class="axis" text-anchor="end">{ format!("batch {N}") }</text>
            { for [4, 8, 12].into_iter().map(shift) }
            { for (0..5).map(|g| line(&sums[g], COLORS[g], g == 4)) }
        </svg>
    }
}

fn legend() -> Html {
    let item = |i: usize| html! { <span class="key"><span class="swatch" style={format!("background:{}", COLORS[i])}></span>{ ARMS[i] }</span> };
    html! { <p class="legend">{ for (0..5).map(item) }{ " (dashed: the recipe shifts; the blind arm's line is dashed where it lies on the full arm's)" }</p> }
}

fn totals(r: &Results) -> Html {
    let top = r.totals.iter().map(|t| t.all()).max().unwrap_or(1).max(1) as f64;
    let base = r.totals[1].all().max(1) as f64;
    html! {
        <table class="sweep">
            <tr><th>{ "arm" }</th><th>{ "production" }</th><th>{ "writing tools" }</th><th>{ "reviews" }</th><th>{ "reading the record" }</th><th>{ "all" }</th><th>{ "against cold" }</th><th></th></tr>
            { for r.totals.iter().enumerate().map(|(g, t)| {
                let width = format!("width:{:.1}%;background:{}", 100.0 * t.all() as f64 / top, COLORS[g]);
                html! {
                    <tr>
                        <th>{ ARMS[g] }</th><td>{ t.production }</td><td>{ t.writing }</td><td>{ t.review }</td><td>{ t.reading }</td><td>{ t.all() }</td>
                        <td>{ format!("{}%", (100.0 * t.all() as f64 / base).round() as i64) }</td>
                        <td class="barcell"><div class="bar" style={width}></div></td>
                    </tr>
                }
            }) }
        </table>
    }
}

fn verdict(v: i64) -> String {
    if v == 0 { "accepted".into() } else { format!("rejected ({v})") }
}

/// The full arm's record after the target: the source's attempts, then
/// the target's; an inherited attempt that decided a recall is lit.
fn record(r: &Results) -> Html {
    let lit = recalled(r);
    html! {
        <table class="sweep record">
            <tr><th>{ "#" }</th><th>{ "from" }</th><th>{ "round" }</th><th>{ "problem" }</th><th>{ "tool" }</th><th>{ "judged at" }</th><th>{ "predicted" }</th><th>{ "observed" }</th><th>{ "verdict" }</th></tr>
            { for r.record.iter().enumerate().map(|(i, a)| {
                let class = classes!(lit.contains(&i).then_some("lit"), (i >= r.inherited).then_some("new"));
                html! {
                    <tr {class}>
                        <th>{ i + 1 }</th><td>{ if i < r.inherited { "source" } else { "target" } }</td><td>{ a[1] }</td>
                        <td>{ problem_name(a[0]) }</td><td class="tool">{ tool_name(a[2]) }</td><td>{ a[3] }</td>
                        <td>{ a[4] }</td><td>{ a[5] }</td><td>{ verdict(a[6]) }</td>
                    </tr>
                }
            }) }
        </table>
    }
}

fn from(v: i64) -> &'static str {
    match v {
        0 => "synthesized",
        1 => "recalled",
        2 => "skipped (the record)",
        _ => "",
    }
}

/// A row per target batch, full arm: the recipe, where the candidate
/// before it came from, the version that ran it, the problem it posed.
fn timeline(r: &Results) -> Html {
    html! {
        <table class="sweep">
            <tr><th>{ "batch" }</th><th>{ "recipe" }</th><th>{ "candidate before it" }</th><th>{ "version" }</th><th>{ "problem read after it" }</th></tr>
            { for (0..N).map(|b| html! {
                <tr class={classes!((r.from[b] == 1).then_some("lit"))}>
                    <th>{ b + 1 }</th><td>{ RECIPES[b / 4] }</td><td>{ from(r.from[b]) }</td><td>{ r.version[b] }</td><td>{ problem_name(r.problem[b]) }</td>
                </tr>
            }) }
        </table>
    }
}

fn background() -> Html {
    html! {
        <section class="panel">
            <h2>{ "Where this comes from" }</h2>
            <p>
                { "Self-improving memory (SIM) gives a harness optimizer a record of its own work: each edit filed under the recurring problem it addressed, with what it was predicted to fix and what it did fix (Yu, Xia, Pan et al., " }
                <a href="https://arxiv.org/abs/2611.18856" target="_blank">{ "Self-Improvement Memory Enables Continual Recursive Self-Improvement" }</a>
                { ", arXiv 2611.18856, 2026). Carried into a new benchmark or a new model, the record beat carrying the harness alone. It is never pruned, and the paper warns that an entry judged in one setting can mislead in another." }
            </p>
            <p>
                { "Here the record is data: an attempt is seven numbers (problem, round, tool, the price of a schema it was judged at, the calls a 100 devices it was predicted to save before its review and those it saved after, the verdict), kept by the Memory library and read by fixed code (Evolve). The problem is the route a device took, read from the history, not a sentence a model writes. Before each revision the record can recall a tool that worked for the problem, or skip one rejected for it in the same world; a recalled tool is not written again, and every revision reads the whole record." }
            </p>
            <p>
                { "The source learns from 1 wood and 1 ore, then 2 wood, then 2 ore; the target brings 2 wood, 1 of each, 2 of each (never seen) and 2 ore. " }
                <a href="https://github.com/softwarewrighter/X_eTaL-RSI/blob/main/experiments/11-self-improving-memory/README.md" target="_blank">{ "Experiment 11's README" }</a>
                { " has the command-line results, among them a problems-only arm and a capped record." }
            </p>
        </section>
    }
}

#[function_component]
pub fn App() -> Html {
    let state = use_state(|| State::with(DEFAULT, None));
    let p = state.params;
    let setter = |f: fn(&mut Params, i64)| {
        let state = state.clone();
        Callback::from(move |v: i64| {
            let mut np = state.params;
            f(&mut np, v);
            state.set(State::with(np, state.results.clone()));
        })
    };
    let src = program(&p);
    let world = |i: usize| format!("{} tokens", PRICES[i]);
    html! {
        <main>
            { chrome::header("11 Self-improving memory", "An optimizer that keeps a record of what it tried, by problem, carried to new work and to a new world. Every number below is computed in your browser by X_eTaL (the Memory, Evolve, Guardian and Policy libraries), from the program at the bottom.") }
            <p class="sim">{ "A deterministic simulation on a small manufacturing world: it shows how such a record works and what it costs, not that a model would write or use one." }</p>
            <section class="panel">
                <h2>{ "Settings" }</h2>
                { slider("learn from", p.window, (3, 12, 3), format!("{} recent tasks", p.window), setter(|p, v| p.window = v)) }
                { slider("read an attempt", p.read, (0, 3000, 100), format!("{} tokens", p.read), setter(|p, v| p.read = v)) }
                { slider("source's schemas", p.source as i64, (0, 2, 1), world(p.source), setter(|p, v| p.source = v as usize)) }
                { slider("target's schemas", p.target as i64, (0, 2, 1), world(p.target), setter(|p, v| p.target = v as usize)) }
                <p class="note">{ "Every arm learns one tool of 2 to 8 ops before every batch, each candidate reviewed by all six guardian layers. A tool's schema costs its price in every prompt; a model call 500 tokens, writing a tool 1500. Try a 3-task window (no lag, little to remember), a dear record, or a source in a world of 2000 where every route was rejected. The page recomputes when a slider is released; allow several seconds." }</p>
            </section>
            { chrome::notice(&state.notice) }
            { for state.results.as_ref().map(|r| html! { <>
                <section class="panel">
                    <h2>{ "Tokens over 16 target batches" }</h2>
                    <p class="note">{ "Three tasks a batch, the recipe shifting every 4. Cumulative tokens of everything each arm spends:" }</p>
                    { chart(r) }
                    { legend() }
                    { totals(r) }
                </section>
                <section class="panel">
                    <h2>{ "The record" }</h2>
                    <p class="note">{ "The full arm's record after the target: the source's attempts, then those it added (savings are calls a 100 devices). An inherited attempt is lit when it decided a recall on the target." }</p>
                    { record(r) }
                </section>
                <section class="panel">
                    <h2>{ "The full arm, batch by batch" }</h2>
                    <p class="note">{ "Before a batch the problem is read from the last task done and the record consulted; a recalled tool is lit." }</p>
                    { timeline(r) }
                </section>
            </> }) }
            { background() }
            <section class="panel">
                <h2>{ "The X_eTaL program this page runs" }</h2>
                <p class="note">{ "Rewritten from the settings and run on every change; the libraries are in libs/Memory, libs/Evolve, libs/Guardian and libs/Policy." }</p>
                { source::block(&src, source::NONE) }
            </section>
            { chrome::footer() }
        </main>
    }
}
