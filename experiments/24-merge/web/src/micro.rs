//! The page's model: the settings, the X_eTaL program written from them
//! (which the page shows, decorated, and runs in the browser), and what
//! it prints read back.

use microscope::run;

/// Leaf counts a reader picks from: one learner, or a tree's leaves
/// (2 or 3 is one level, 4 two levels of 2, 8 three of 2, 27 three of 3).
pub const LEAVES: [i64; 6] = [1, 2, 3, 4, 8, 27];
/// How often a diagnosis is wrong: never, one in four, one in two.
pub const WRONG: [i64; 3] = [0, 4, 2];
/// How a leaf decides on an edit: (check, passed tasks sampled).
pub const WAYS: [(i64, i64); 4] = [(0, 0), (1, 0), (1, 4), (1, 99)];
/// Epochs, and rounds an epoch.
pub const EPOCHS: usize = 5;
pub const ROUNDS: i64 = 2;
/// Columns of a report row.
pub const COLS: usize = 12;

/// What the reader sets (indexes into the tables above, or rule
/// numbers): leaves, the split rule (1 topic, 2 skill, 3 failure, 4
/// random), the merge rule (1 union, 2 whole, 3 child by child, 4 child
/// by child with validation), the way a leaf validates, how often a
/// diagnosis is wrong, the seed (0 to 7), and reflection (0 or 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub leaves: usize,
    pub split: i64,
    pub merge: i64,
    pub way: usize,
    pub wrong: usize,
    pub seed: i64,
    pub reflect: i64,
}

/// Experiment 24's seed-0 run: 8 leaves at random, child by child, every
/// passed task validated, one diagnosis in four wrong.
pub const DEFAULT: Params = Params { leaves: 4, split: 4, merge: 3, way: 3, wrong: 1, seed: 0, reflect: 0 };

/// One entry of the repository: kind, key, value, source task, version,
/// status, and (for a term) the concept the key truly names.
pub type Entry = [i64; 7];

/// What the program printed.
#[derive(Clone, Debug, PartialEq)]
pub struct Results {
    /// A row for the start and one per epoch: epoch, training answered,
    /// held-out answered, terms and rules, kept, rejected, regressions,
    /// stalls, duplicates, conflicts, tokens, merges rejected.
    pub report: Vec<[i64; COLS]>,
    /// The terms and rules at the end, retired ones too.
    pub entries: Vec<Entry>,
    /// Rejected edits remembered (reflection).
    pub memory: i64,
}

/// The program for `p`: what the page runs and shows.
pub fn program(p: &Params) -> String {
    let leaves = LEAVES[p.leaves];
    let e = WRONG[p.wrong];
    let (check, s) = WAYS[p.way];
    let w = 1000 * p.seed;
    let Params { split, merge, reflect, .. } = *p;
    format!(
        r#"## Recursa's learners on this page: from an empty repository, {EPOCHS}
## epochs of {ROUNDS} rounds on the firm's 36 training tasks; the 12
## held-out tasks only scored. A deterministic simulation: scripted
## diagnoses, wrong by rule, and tokens priced, not measured.
"co:" u_se< "Corpus"
"kn:" u_se< "Knowledge"
"le:" u_se< "Learners"
D := co:d_ocuments @
T := co:t_asks @
TL := (1 co:i_n T) le:s_ubset T
RL := D co:t_ruth TL
TV := (2 co:i_n T) le:s_ubset T
RV := D co:t_ruth TV
TH := (3 co:i_n T) le:s_ubset T
RH := D co:t_ruth TH
prices := (400, 10, 40, 30, 3, 15)
## A leaf: 4 diagnoses a round, one in {e} wrong (0: never), seed {w};
## an edit kept by check {check} on its task and {s} passed tasks;
## reflection {reflect}.
leaf := (4, {s}, {e}, {w}, {check}, 300, {reflect}, 0)
## The tree: {leaves} leaves split by rule {split}, merged by rule {merge}.
tree := ({split}, {leaves}, {EPOCHS}, {ROUNDS}, {merge})
(K, report) := (D, prices, leaf, tree) le:t_ree (kn:e_mpty @, (TL, RL, TV, RV), (TH, RH))
r_avel report
## The terms and rules at the end, with the concept each term truly names.
(en, ek, ev, es, er, et) := K
on := w_here en < 3
t_ally on
r_avel on s_elect kn:r_ows K
co:c_oncept on s_elect ek
le:m_emory K
"#
    )
}

/// Run the program for `p` and read what it printed.
pub fn results(p: &Params) -> Result<Results, String> {
    let out = run::output(&program(p), 5)?;
    let num = |i: usize, n: usize| run::numbers::<i64>(&out[i], n);
    let rep = num(0, (EPOCHS + 1) * COLS)?;
    let n = num(1, 1)?[0] as usize;
    let rows = if n == 0 { vec![] } else { num(2, 6 * n)? };
    let truth = if n == 0 { vec![] } else { num(3, n)? };
    let memory = num(4, 1)?[0];
    Ok(Results {
        report: rep.chunks(COLS).map(|c| c.try_into().unwrap()).collect(),
        entries: rows.chunks(6).zip(truth).map(|(c, t)| [c[0], c[1], c[2], c[3], c[4], c[5], t]).collect(),
        memory,
    })
}

/// The active term entries whose label is shared by terms of two or
/// more true concepts: wrong joins (every search for one finds the
/// other). Indexes into `entries`.
pub fn joined(r: &Results) -> Vec<usize> {
    let active: Vec<(usize, &Entry)> = r.entries.iter().enumerate().filter(|(_, e)| e[0] == 1 && e[5] == 1).collect();
    active
        .iter()
        .filter(|(_, e)| active.iter().any(|(_, f)| f[2] == e[2] && f[6] != e[6]))
        .map(|(i, _)| *i)
        .collect()
}

/// A term's name: concept c's k-th term (the firm's vocabulary is
/// numbered, 3 terms a concept).
pub fn term_name(t: i64) -> String {
    format!("term {t} (concept {}, form {})", 1 + (t - 1) / 3, 1 + (t - 1) % 3)
}
