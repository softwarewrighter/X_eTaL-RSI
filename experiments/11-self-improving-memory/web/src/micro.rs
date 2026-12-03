//! The page's model: the settings, the X_eTaL program written from them
//! (which the page shows, decorated, and runs in the browser), and what
//! it prints read back.

use microscope::run;

/// The prices of a tool's schema in every prompt, the worlds a reader
/// picks from (tokens).
pub const PRICES: [i64; 3] = [20, 200, 2000];

/// What the reader sets: the window every arm learns from (tasks), what
/// reading one attempt of the record costs (tokens), and the world of
/// the source and of the target (indexes into PRICES).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub window: i64,
    pub read: i64,
    pub source: usize,
    pub target: usize,
}

/// The command-line experiment's first case: a 6-task window, 100 tokens
/// an attempt, both worlds at 20.
pub const DEFAULT: Params = Params { window: 6, read: 100, source: 0, target: 0 };

/// The number of target batches.
pub const N: usize = 16;

/// The arms, in the program's order.
pub const ARMS: usize = 5;

/// The task sizes, cycled through each recipe's four batches.
const QS: [i64; 12] = [2, 3, 1, 4, 2, 3, 3, 1, 2, 2, 4, 3];

/// Batches of three tasks (q w r), four for each recipe, as numbers.
fn stream(recipes: &[(i64, i64)]) -> String {
    let mut v = Vec::new();
    for &(w, r) in recipes {
        for q in QS {
            v.push(format!("{q} {w} {r}"));
        }
    }
    v.join(" ")
}

/// The source's recipes: 1 wood and 1 ore, 2 wood, 2 ore.
pub const SOURCE: [(i64, i64); 3] = [(1, 1), (2, 1), (1, 2)];
/// The target's: 2 wood, 1 of each, 2 of each (new), 2 ore.
pub const TARGET: [(i64, i64); 4] = [(2, 1), (1, 1), (2, 2), (1, 2)];

/// One arm's tokens in all.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Totals {
    pub production: i64,
    pub writing: i64,
    pub review: i64,
    pub reading: i64,
}

impl Totals {
    pub fn all(&self) -> i64 {
        self.production + self.writing + self.review + self.reading
    }
}

/// One attempt of the record: problem, round, tool key, context,
/// predicted, observed, verdict.
pub type Attempt = [i64; 7];

/// What the program printed.
#[derive(Clone, Debug, PartialEq)]
pub struct Results {
    /// Every token each target batch spent, for fixed, cold, transfer,
    /// full and blind.
    pub per_batch: Vec<Vec<i64>>,
    /// The full arm's candidate before each batch: -1 none, 0
    /// synthesized, 1 recalled, 2 skipped by the record.
    pub from: Vec<i64>,
    /// The version that ran each batch, full arm.
    pub version: Vec<i64>,
    /// The problem each batch's last task posed.
    pub problem: Vec<i64>,
    /// The full arm's record after the target; its first `inherited`
    /// attempts are the source's.
    pub record: Vec<Attempt>,
    pub inherited: usize,
    /// Fixed, cold, transfer, full, blind.
    pub totals: Vec<Totals>,
}

/// The program for `p`: what the page runs and shows.
pub fn program(p: &Params) -> String {
    let Params { window, read, source, target } = *p;
    let (sp, tp) = (PRICES[source], PRICES[target]);
    let (src, tgt) = (stream(&SOURCE), stream(&TARGET));
    format!(
        r#"## Experiment 11 on this page: a source run leaves a harness and a
## record of its attempts; five arms continue on a target. A
## deterministic simulation on the Workshop world; a model call costs
## 500 tokens, writing a tool 1500.
"po:" u_se< "Policy"
"ev:" u_se< "Evolve"
"gd:" u_se< "Guardian"
"mm:" u_se< "Memory"
source := 12 3 3 r_eshape {src}
target := 16 3 3 r_eshape {tgt}
## (suite, allowed ops, most tools, call, per tool, write a tool, layers)
u:s_ettings := {{ per -> (3 3 r_eshape 2 1 1 2 2 1 2 1 2, 1 2 3 4 5 6 7, 6, 500, per, 1500, 6) }}
none := (po:n_one 8, 60)
## One tool of 2 to 8 ops from the last {window} tasks, before every batch.
o := 2 8 1 {window} 1 0
## The source, schemas at {sp} tokens, with full memory (mode 2).
(hs, js, Ms, rs) := ((u:s_ettings {sp}), {read}) ev:r_emember (o c_at 2, none, mm:e_mpty @, source)
Hs := gd:a_ctive hs
## The target, schemas at {tp}; the record read at {read} tokens an attempt.
G := (u:s_ettings {tp}, {read})
(h1, j1, M1, ra) := G ev:r_emember (2 8 1 {window} 0 0 0, none, mm:e_mpty @, target)
(h2, j2, M2, rc) := G ev:r_emember (o c_at 0, none, mm:e_mpty @, target)
(h3, j3, M3, rt) := G ev:r_emember (o c_at 0, Hs, mm:e_mpty @, target)
(h4, j4, M4, rf) := G ev:r_emember (o c_at 2, Hs, Ms, target)
(h5, j5, M5, rb) := G ev:r_emember (o c_at 3, Hs, Ms, target)
## Each batch's tokens: production, writing, review, reading the record.
u:b_atch := {{ rep -> '+ r_/_2 4 5 6 7 s_elect_2 rep }}
(u:b_atch ra) c_at (u:b_atch rc) c_at (u:b_atch rt) c_at (u:b_atch rf) c_at u:b_atch rb
8 s_elect_2 rf
2 s_elect_2 rf
9 s_elect_2 rf
mm:s_ize Ms
mm:s_ize M4
r_avel mm:r_ows M4
u:t_otals := {{ rep -> '+ r_/ 4 5 6 7 s_elect_2 rep }}
(u:t_otals ra) c_at (u:t_otals rc) c_at (u:t_otals rt) c_at (u:t_otals rf) c_at u:t_otals rb
"#
    )
}

/// Run the program for `p` and read what it printed.
pub fn results(p: &Params) -> Result<Results, String> {
    let out = run::output(&program(p), 8)?;
    let num = |i: usize, n: usize| run::numbers::<i64>(&out[i], n);
    let all = num(0, ARMS * N)?;
    let inherited = num(4, 1)?[0] as usize;
    let size = num(5, 1)?[0] as usize;
    let rows = num(6, 7 * size)?;
    let t = num(7, 4 * ARMS)?;
    Ok(Results {
        per_batch: all.chunks(N).map(|c| c.to_vec()).collect(),
        from: num(1, N)?,
        version: num(2, N)?,
        problem: num(3, N)?,
        record: rows.chunks(7).map(|c| [c[0], c[1], c[2], c[3], c[4], c[5], c[6]]).collect(),
        inherited,
        totals: t.chunks(4).map(|c| Totals { production: c[0], writing: c[1], review: c[2], reading: c[3] }).collect(),
    })
}

/// A problem's name: the route a device took (10 * wood + ore).
pub fn problem_name(p: i64) -> String {
    match p {
        0 => "none".into(),
        11 => "1 wood, 1 ore".into(),
        21 => "2 wood".into(),
        12 => "2 ore".into(),
        22 => "2 of each".into(),
        _ => format!("{} wood, {} ore", p / 10, p % 10),
    }
}

/// A tool's ops, from its key (eight base-10 digits), by name.
pub fn tool_name(key: i64) -> String {
    const NAMES: [&str; 10] = ["", "forest", "wood", "mine", "ore", "workshop", "make", "store", "deliver", "look"];
    let digits: Vec<usize> = format!("{key:08}").bytes().map(|b| (b - b'0') as usize).collect();
    digits.into_iter().filter(|d| *d != 0).map(|d| NAMES[d]).collect::<Vec<_>>().join(" > ")
}

/// The record's attempts that decided a recall on the target: for each
/// target batch whose candidate was recalled, the inherited or earlier
/// accepted attempt with the same problem and tool. Indexes into
/// `record`.
pub fn recalled(r: &Results) -> Vec<usize> {
    let mut lit = Vec::new();
    for a in &r.record[r.inherited..] {
        let b = a[1] as usize;
        if (1..=N).contains(&b) && r.from[b - 1] == 1 {
            if let Some(i) = r.record.iter().position(|e| e[0] == a[0] && e[2] == a[2] && e[6] == 0) {
                lit.push(i);
            }
        }
    }
    lit
}
