//! The page: the settings, training and held-out tasks answered epoch by
//! epoch, what the learners did and wasted, the repository they built
//! (its provenance, wrong joins lit), Recursa's experiments here in
//! brief, where this comes from, and the X_eTaL program, decorated.

use microscope::{chrome, source};
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::micro::{joined, program, results, term_name, Params, Results, DEFAULT, EPOCHS, LEAVES, ROUNDS, WRONG};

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

const SPLITS: [&str; 4] = ["topic (the concept asked about)", "skill (the practice group)", "failure (what a diagnosis proposes)", "random"];
const MERGES: [&str; 4] = ["union, unchecked", "the whole merge, checked", "child by child, checked", "child by child, with validation tasks"];
const WAYS: [&str; 4] = ["keep every edit", "its task must improve", "and 4 passed tasks hold", "and every passed task holds"];
const TRAIN: &str = "#2f6fd0";
const HELD: &str = "#2f9e6f";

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

/// Training (of 36) and held-out (of 12) tasks answered, as shares,
/// epoch by epoch.
fn chart(r: &Results) -> Html {
    let (w, h, pad) = (640.0, 260.0, 44.0);
    let x = |t: f64| pad + (w - 2.0 * pad) * t / EPOCHS as f64;
    let y = |v: f64| h - pad - (h - 2.0 * pad) * v;
    let line = |col: usize, of: f64, color: &str| {
        let pts: Vec<String> = r.report.iter().map(|row| format!("{:.1},{:.1}", x(row[0] as f64), y(row[col] as f64 / of))).collect();
        html! { <polyline points={pts.join(" ")} fill="none" stroke={color.to_string()} stroke-width="2.5" /> }
    };
    html! {
        <svg class="chart" viewBox={format!("0 0 {w} {h}")} role="img" aria-label="tasks answered by epoch">
            <line x1={pad.to_string()} y1={(h - pad).to_string()} x2={(w - pad).to_string()} y2={(h - pad).to_string()} stroke="#888" />
            <line x1={pad.to_string()} y1={pad.to_string()} x2={pad.to_string()} y2={(h - pad).to_string()} stroke="#888" />
            <text x={pad.to_string()} y={(pad - 8.0).to_string()} class="axis">{ "all answered" }</text>
            <text x={(w - pad).to_string()} y={(h - pad + 18.0).to_string()} class="axis" text-anchor="end">{ format!("epoch {EPOCHS} (round {})", EPOCHS as i64 * ROUNDS) }</text>
            { line(1, 36.0, TRAIN) }
            { line(2, 12.0, HELD) }
        </svg>
    }
}

fn legend() -> Html {
    let key = |c: &str, t: &str| html! { <span class="key"><span class="swatch" style={format!("background:{c}")}></span>{ t.to_string() }</span> };
    html! { <p class="legend">{ key(TRAIN, "training tasks answered exactly (of 36)") }{ key(HELD, "held-out tasks (of 12; never shown to a learner)") }</p> }
}

fn epochs(r: &Results) -> Html {
    let heads = ["epoch", "training", "held-out", "terms and rules", "edits kept", "rejected", "regressions", "stalls", "duplicates", "conflicts", "tokens", "merges refused"];
    html! {
        <table class="sweep">
            <tr>{ for heads.iter().map(|h| html! { <th>{ *h }</th> }) }</tr>
            { for r.report.iter().map(|row| html! {
                <tr>{ for row.iter().map(|v| html! { <td>{ *v }</td> }) }</tr>
            }) }
        </table>
    }
}

/// The terms and rules at the end, in the order learned: a term's
/// label, the concept it truly names, where it was learned and when; a
/// wrong join lit, a retired entry struck.
fn repository(r: &Results) -> Html {
    let lit = joined(r);
    let what = |e: &[i64; 7]| -> String {
        match e[0] {
            1 => format!("{} labeled concept {}", term_name(e[1]), e[2]),
            _ if e[1] == 1 => "rule 1: scope by the matter's practice group".into(),
            _ => "rule 2: current versions only".into(),
        }
    };
    html! {
        <table class="sweep repo">
            <tr><th>{ "#" }</th><th>{ "entry" }</th><th>{ "truly names" }</th><th>{ "learned from training task" }</th><th>{ "epoch" }</th><th>{ "status" }</th></tr>
            { for r.entries.iter().enumerate().map(|(i, e)| {
                let right = if e[0] == 1 { format!("concept {}", e[6]) } else { String::new() };
                let class = classes!(lit.contains(&i).then_some("lit"), (e[5] == 0).then_some("retired"));
                html! {
                    <tr {class}>
                        <th>{ i + 1 }</th><td class="tool">{ what(e) }</td><td class="tool">{ right }</td>
                        <td>{ e[3] }</td><td>{ e[4] }</td><td>{ if e[5] == 1 { "active" } else { "retired" } }</td>
                    </tr>
                }
            }) }
        </table>
    }
}

fn recursa() -> Html {
    let exp = |n: &str, slug: &str, what: &str| html! {
        <li><a href={format!("https://github.com/softwarewrighter/X_eTaL-RSI/blob/main/experiments/{slug}/README.md")} target="_blank">{ n.to_string() }</a>{ format!(": {what}") }</li>
    };
    html! {
        <section class="panel">
            <h2>{ "Recursa's experiments here, in brief" }</h2>
            <ul class="tools">
                { exp("20 harness", "20-harness", "a composed program reads a fifth of the input tokens of one call per operation, less as results grow; the synonyms alone answer fewer held-out tasks than no knowledge at all") }
                { exp("21 bootstrap", "21-bootstrap", "an index from the engagement records halves what searches list and changes no answer, but the tokens barely move; an index read off the keywords undoes learned scope") }
                { exp("22 single learner", "22-learner", "stricter validation removes regressions at up to 3.4 times the tokens; held-out success barely moves; the strictest stalls on a latent wrong label") }
                { exp("23 split learners", "23-multi", "leaves learn faster early but end no better than one learner, at equal rounds or equal tokens; duplicates grow with the leaves; reflection that never forgets hurts") }
                { exp("24 merge", "24-merge", "checked merges never regress; checking the whole merge is worst; child by child pays with 8 small leaves and loses with 2 large ones") }
            </ul>
            <p class="note">{ "Each is summed over seeds at the command line; this page runs one seed at a time." }</p>
        </section>
    }
}

fn background() -> Html {
    html! {
        <section class="panel">
            <h2>{ "Where this comes from" }</h2>
            <p>
                { "Recursa (Zhu, Lin, Shi, Lin, Zhou, " }
                <a href="https://arxiv.org/abs/2611.04035" target="_blank">{ "Recursa: Toward Recursively Self-Improving Foundation Model Systems" }</a>
                { ", arXiv 2611.04035, 2026) improves a knowledge repository rather than a model's weights: learners solve training tasks, diagnose failures, edit the repository and keep an edit only if it validates; learners split the tasks, learn side by side and their revisions are merged. It reports held-out success rising from 30% to 55% on a legal benchmark, split learners well above one." }
            </p>
            <p>
                { "Here the domain is a fictional firm's 120 documents (concepts under several terms, practice groups that keywords misname, superseded versions), its tasks with exact answers, and a repository of terms and rules as data. The learner is fixed code; its diagnoses are scripted and wrong by rule, labeling a concept as another, which joins two concepts when the label is taken. " }
                <a href="https://github.com/softwarewrighter/X_eTaL-RSI/blob/main/docs/papers/recursa.md" target="_blank">{ "The Recursa page" }</a>
                { " maps the paper onto these experiments." }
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
    let leaves = LEAVES[p.leaves];
    let wrong = match WRONG[p.wrong] { 0 => "never".to_string(), n => format!("one in {n}") };
    html! {
        <main>
            { chrome::header("24 Recursa's learners", "A learner, or a tree of them, improving a knowledge repository: solve, diagnose, edit, validate, then merge what the leaves learned. Every number below is computed in your browser by X_eTaL (the Learners, Knowledge and Corpus libraries), from the program at the bottom.") }
            <p class="sim">{ "A deterministic simulation: diagnoses are scripted and wrong by rule, tokens are priced; it shows how such learners work and fail, not that a model would learn this way." }</p>
            <section class="panel">
                <h2>{ "Settings" }</h2>
                { slider("leaves", p.leaves as i64, (0, 5), if leaves == 1 { "1 (a single learner)".into() } else { leaves.to_string() }, setter(|p, v| p.leaves = v as usize)) }
                { slider("split by", p.split, (1, 4), SPLITS[p.split as usize - 1].into(), setter(|p, v| p.split = v)) }
                { slider("merge", p.merge, (1, 4), MERGES[p.merge as usize - 1].into(), setter(|p, v| p.merge = v)) }
                { slider("keep an edit if", p.way as i64, (0, 3), WAYS[p.way].into(), setter(|p, v| p.way = v as usize)) }
                { slider("a diagnosis is wrong", p.wrong as i64, (0, 2), wrong, setter(|p, v| p.wrong = v as usize)) }
                { slider("seed", p.seed, (0, 7), p.seed.to_string(), setter(|p, v| p.seed = v)) }
                { slider("reflection", p.reflect, (0, 1), if p.reflect == 1 { "rejected edits remembered".into() } else { "none".into() }, setter(|p, v| p.reflect = v)) }
                <p class="note">{ format!("{EPOCHS} epochs of {ROUNDS} rounds from an empty repository; in each, every leaf learns on its own tasks with 4 diagnoses a round, then the leaves' learning is merged. Try never-wrong diagnoses, 2 leaves by topic merged child by child (the same leaf refused again and again), or one learner with reflection. The page recomputes when a slider is released; allow several seconds, more for one learner checking every passed task.") }</p>
            </section>
            { chrome::notice(&state.notice) }
            { for state.results.as_ref().map(|r| html! { <>
                <section class="panel">
                    <h2>{ "Tasks answered, epoch by epoch" }</h2>
                    { chart(r) }
                    { legend() }
                    { epochs(r) }
                    <p class="note">{ format!("Regressions: training tasks answered at an epoch's start and not at its end. Stalls: leaf rounds with a failed task and no edit kept. Duplicates: edits another leaf had already learned. Conflicts: entries one leaf added that another retired. Rejected edits remembered: {}.", r.memory) }</p>
                </section>
                <section class="panel">
                    <h2>{ "The repository" }</h2>
                    <p class="note">{ "The terms and rules learned, in order, each with the training task it was learned from and the epoch whose merge added it. A label is only a name; a term under a label of its own is harmless. Lit: a wrong join, a label shared by terms of two concepts, so every search for one finds the other. Struck: retired (nothing is deleted)." }</p>
                    { repository(r) }
                </section>
            </> }) }
            { recursa() }
            { background() }
            <section class="panel">
                <h2>{ "The X_eTaL program this page runs" }</h2>
                <p class="note">{ "Rewritten from the settings and run on every change; the libraries are in libs/Learners, libs/Knowledge and libs/Corpus." }</p>
                { source::block(&src, source::NONE) }
            </section>
            { chrome::footer() }
        </main>
    }
}
