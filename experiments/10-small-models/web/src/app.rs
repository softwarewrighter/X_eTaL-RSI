//! The page: the choice of model and guardian, the cumulative tokens of
//! fixed, synth and the model, their totals, the model's answers batch
//! by batch (with the end of each reply), every recording at a glance,
//! where the experiment comes from, and the X_eTaL program, drawn
//! decorated.

use microscope::{chrome, source};
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::micro::{program, recordings, results, tail, tool_name, window_recipe, Params, Recording, Results, DEFAULT, N};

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

const COLORS: [&str; 3] = ["#7a7a7a", "#c0792f", "#2f6fd0"];
const LAYERS: [&str; 6] = [
    "1: it builds (Exo's default)",
    "2: and only allowed ops",
    "3: and no more tools than the prompt affords",
    "4: and a test suite done",
    "5: and held-out work at no more tokens",
    "6: and strictly better on recent work",
];

/// A labeled slider; `show` writes its value. The page recomputes on
/// release.
fn slider(label: &str, value: i64, (lo, hi): (i64, i64), show: String, set: Callback<i64>) -> Html {
    let onchange = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlInputElement>().value().parse().unwrap_or(lo);
        set.emit(v);
    });
    html! {
        <label class="slider">
            <span class="name">{ label }</span>
            <input type="range" min={lo.to_string()} max={hi.to_string()} step="1" value={value.to_string()} {onchange} />
            <span class="value">{ show }</span>
        </label>
    }
}

/// Cumulative tokens by batch, a line per arm.
fn chart(r: &Results) -> Html {
    let (w, h, pad) = (640.0, 300.0, 44.0);
    let sums: Vec<Vec<i64>> = r
        .per_batch
        .iter()
        .map(|v| {
            v.iter()
                .scan(0, |s, x| {
                    *s += x;
                    Some(*s)
                })
                .collect()
        })
        .collect();
    let top = sums.iter().flatten().copied().max().unwrap_or(1).max(1) as f64;
    let x = |t: f64| pad + (w - 2.0 * pad) * t / N as f64;
    let y = |v: f64| h - pad - (h - 2.0 * pad) * v / top;
    let line = |vals: &[i64], color: &str| {
        let pts: Vec<String> = std::iter::once((0.0, 0.0))
            .chain(vals.iter().enumerate().map(|(i, v)| ((i + 1) as f64, *v as f64)))
            .map(|(t, v)| format!("{:.1},{:.1}", x(t), y(v)))
            .collect();
        html! { <polyline points={pts.join(" ")} fill="none" stroke={color.to_string()} stroke-width="2.5" /> }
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
            { for [4, 8].into_iter().map(shift) }
            { for (0..3).map(|g| line(&sums[g], COLORS[g])) }
        </svg>
    }
}

fn names(model: &str) -> [String; 3] {
    ["fixed: no tools".into(), "synth: the journal's best sequence, counted".into(), model.to_string()]
}

fn legend(model: &str) -> Html {
    let n = names(model);
    let item = |i: usize| html! { <span class="key"><span class="swatch" style={format!("background:{}", COLORS[i])}></span>{ n[i].clone() }</span> };
    html! { <p class="legend">{ for (0..3).map(item) }{ " (dashed: the recipe shifts)" }</p> }
}

fn totals(r: &Results, model: &str) -> Html {
    let n = names(model);
    let top = r.totals.iter().map(|t| t.all()).max().unwrap_or(1).max(1) as f64;
    let base = r.totals[0].all().max(1) as f64;
    html! {
        <table class="sweep">
            <tr><th>{ "arm" }</th><th>{ "production" }</th><th>{ "writing tools" }</th><th>{ "reviews" }</th><th>{ "all" }</th><th>{ "against fixed" }</th><th></th></tr>
            { for r.totals.iter().enumerate().map(|(g, t)| {
                let width = format!("width:{:.1}%;background:{}", 100.0 * t.all() as f64 / top, COLORS[g]);
                html! {
                    <tr>
                        <th>{ n[g].clone() }</th><td>{ t.production }</td><td>{ t.writing }</td><td>{ t.review }</td><td>{ t.all() }</td>
                        <td>{ format!("{}%", (100.0 * t.all() as f64 / base).round() as i64) }</td>
                        <td class="barcell"><div class="bar" style={width}></div></td>
                    </tr>
                }
            }) }
        </table>
    }
}

fn verdict(v: i64) -> String {
    match v {
        -1 => "".into(),
        0 => "accepted".into(),
        _ => format!("rejected at layer {v}"),
    }
}

fn status(s: &str) -> &'static str {
    match s {
        "ok" => "a tool",
        "no-tool" => "no tool",
        "unknown-action" => "an unknown action",
        "too-long" => "too long",
        _ => "?",
    }
}

/// The model's answers, a row per revision, with the end of each reply.
fn answers(rec: &Recording, r: &Results) -> Html {
    html! {
        <table class="sweep">
            <tr><th>{ "batch" }</th><th>{ "learning from" }</th><th>{ "answered" }</th><th>{ "tool" }</th><th>{ "tokens" }</th><th>{ "seconds" }</th><th>{ "verdict" }</th><th>{ "synth's verdict" }</th></tr>
            { for rec.answers.iter().map(|a| {
                let b = a.batch;
                let class = classes!((r.model[b - 1] == 0).then_some("lit"), (a.status != "ok").then_some("status-bad"));
                let cut = if a.finish_reason == "length" { " (cut off at the limit)" } else { "" };
                html! { <>
                    <tr {class}>
                        <th>{ b }</th><td class="left">{ window_recipe(b) }</td><td class="left">{ format!("{}{cut}", status(&a.status)) }</td>
                        <td class="tool">{ tool_name(&a.ops) }</td><td>{ a.completion_tokens }</td><td>{ format!("{:.0}", a.seconds) }</td>
                        <td class="left">{ verdict(r.model[b - 1]) }</td><td class="left">{ verdict(r.synth[b - 1]) }</td>
                    </tr>
                    <tr><td></td><td colspan="7" class="left">
                        <details class="reply"><summary>{ "the end of the reply" }</summary><pre>{ tail(&a.reply, 700) }</pre></details>
                    </td></tr>
                </> }
            }) }
        </table>
    }
}

/// Every recording at a glance: usable answers, tokens, time.
fn glance(recs: &[Recording], chosen: usize) -> Html {
    html! {
        <table class="sweep">
            <tr><th>{ "recording" }</th><th>{ "usable answers" }</th><th>{ "completion tokens" }</th><th>{ "seconds" }</th><th>{ "tokens a second" }</th></tr>
            { for recs.iter().enumerate().map(|(i, rec)| {
                let tokens: i64 = rec.answers.iter().map(|a| a.completion_tokens).sum();
                let secs: f64 = rec.answers.iter().map(|a| a.seconds).sum();
                html! {
                    <tr class={classes!((i == chosen).then_some("lit"))}>
                        <th>{ rec.title }</th><td>{ format!("{} of {}", rec.usable(), rec.answers.len()) }</td><td>{ tokens }</td>
                        <td>{ format!("{secs:.0}") }</td><td>{ format!("{:.0}", tokens as f64 / secs.max(1.0)) }</td>
                    </tr>
                }
            }) }
        </table>
    }
}

fn background() -> Html {
    html! {
        <section class="panel">
            <h2>{ "Where this comes from" }</h2>
            <p>
                { "Exo (" }
                <a href="https://arxiv.org/abs/2611.00463" target="_blank">{ "arXiv 2611.00463" }</a>
                { ") lets a frozen model rewrite the harness it runs in; it reports that a smaller model benefited little, and that its default guardian checks only that a replacement builds. Here small local models are asked for the tool: each was shown the last 6 tasks of the work as action names and asked to end with a line TOOL: action action ... (temperature 0, seed 1, up to 4096 tokens), and again sampled at temperature 0.6: sampled, the Ouro models mostly answered without reasoning first." }
            </p>
            <p>
                { "Ouro (ByteDance Seed, " }
                <a href="https://arxiv.org/abs/2510.25741" target="_blank">{ "arXiv 2510.25741" }</a>
                { ") is a looped language model: its layers run several times for every token (4 in training), a count set when it is loaded, so the count is a dial on compute. It ran on llama.cpp built from the unmerged Ouro support (pull request 29823) on an M1 Max; Qwen3-1.7B is a stock model of similar size. The answers were recorded once and are replayed here, so this page calls no model." }
            </p>
            <p>
                <a href="https://github.com/softwarewrighter/X_eTaL-RSI/blob/main/experiments/10-small-models/README.md" target="_blank">{ "Experiment 10's README" }</a>
                { " has every arm side by side, the claims checked and the limits: one recording a model and temperature, one prompt." }
            </p>
        </section>
    }
}

#[function_component]
pub fn App() -> Html {
    let recs = use_memo((), |_| recordings());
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
    let rec = &recs[p.model];
    html! {
        <main>
            { chrome::header("10 Small models", "Small local models propose the tools a harness learns: Ouro, a looped model, at several loop counts, and a stock Qwen3. Their answers were recorded once; every number below is computed in your browser by X_eTaL (the Evolve, Guardian and Policy libraries), replaying them from the program at the bottom.") }
            <p class="sim">{ "The proposals are real model output; the world, its expert doing the work, and the token prices are a deterministic simulation. One recording a model and temperature: what these models said to this prompt, not a benchmark." }</p>
            <section class="panel">
                <h2>{ "Settings" }</h2>
                { slider("model", p.model as i64, (0, recs.len() as i64 - 1), rec.title.to_string(), setter(|p, v| p.model = v as usize)) }
                { slider("guardian checks", p.layers, (1, 6), LAYERS[p.layers as usize - 1].to_string(), setter(|p, v| p.layers = v)) }
                <p class="note">{ "Before every batch from the second, one tool of up to 8 ops: the synthesizer's (the most calls saved among the last 6 tasks' sequences) or the model's, each reviewed by the guardian layers chosen. A model call costs 500 tokens, a tool's schema 20 in every prompt, writing a tool 1500. Try Qwen3 with only the first layer, then with all six." }</p>
            </section>
            { chrome::notice(&state.notice) }
            { for state.results.as_ref().map(|r| html! { <>
                <section class="panel">
                    <h2>{ "Tokens over 12 batches" }</h2>
                    <p class="note">{ "Three tasks a batch; one wood and one ore a device, then two wood from batch 5, two ore from batch 9. Cumulative tokens of everything each arm spends:" }</p>
                    { chart(r) }
                    { legend(rec.title) }
                    { totals(r, rec.title) }
                </section>
                <section class="panel">
                    <h2>{ "What the model answered" }</h2>
                    <p class="note">{ "Each revision's answer, as recorded: what it proposed, what it spent, and what the guardian made of it (accepted rows lit). Open a row for the end of the reply." }</p>
                    { answers(rec, r) }
                </section>
            </> }) }
            <section class="panel">
                <h2>{ "Every recording" }</h2>
                <p class="note">{ "A usable answer names a tool of known actions that fits 8 ops. The model's own tokens are not in the totals above, which price the simulated world." }</p>
                { glance(&recs, p.model) }
            </section>
            { background() }
            <section class="panel">
                <h2>{ "The X_eTaL program this page runs" }</h2>
                <p class="note">{ "Rewritten from the settings and run on every change; the libraries are in libs/Evolve, libs/Guardian and libs/Policy, the recordings in experiments/10-small-models/rec." }</p>
                { source::block(&src, source::NONE) }
            </section>
            { chrome::footer() }
        </main>
    }
}
