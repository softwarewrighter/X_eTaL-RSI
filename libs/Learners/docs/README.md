# Learners

The learning procedures over a Knowledge repository: solve, diagnose,
edit, validate, round after round.

```
"le:" u_se< "Learners"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `le:` is the
recommended alias. It uses [Corpus](../../Corpus/docs/README.md) and
[Knowledge](../../Knowledge/docs/README.md).

Recursa (arXiv 2611.04035) improves its knowledge repository with a
learner: solve the learning tasks, diagnose a failure from its trace,
edit the repository, validate the edit, keep it only if nothing
regresses. Here the learner is fixed code and the repository is data
(plan A1).

## Edits

An edit is a matrix of Knowledge entries, a row each (kind, key, value,
source, version, status). A row with status 1 is added; a row with
status 0 retires the active entries of the same kind, key and value.
Nothing is deleted.

## Diagnosis

A diagnosis reads a failed learning task's answer against its
reference (learning tasks have references; held-out tasks are never
shown) and proposes the first edit that applies (one that changes the
repository and is not remembered as rejected):

1. an extra document about another concept, found through a learned
   term: retire the entries that map its term to the task's concepts;
2. a missed document under a term not searched: map the task's term
   and that term to one concept, labeled by the concept of the
   reference's documents;
3. a miss or an extra explained by scope (the matter's group against a
   document's keywords): rule 1;
4. an extra that a later version supersedes: rule 2.

Rows already in force are left out; an edit with no rows means
nothing applies. A diagnosis can be told to be wrong: it then labels
the concept as the next one. A wrong label alone breaks nothing; it
does harm when the label is also another concept's, which joins the
two concepts (every search for one finds the other).

## Rounds

`r_ound` solves every learning task, diagnoses up to `b` failed ones
(taken in turn, from a place that moves with the round) one after
another on the repository as it stands, and decides on each edit by
`check`:

| check | An edit is kept if |
| ----- | ------------------ |
| 0 | always |
| 1 | its task has fewer errors, and none of `s` passed learning tasks (taken in turn; 99: all) fails |
| 2 | as 1, and no passed validation task fails either |

One diagnosis in `e` is wrong (0: none), which ones set by a hash of
the task (concept, term, group, type) and of the round's number plus
`w`: the same task is wrong in the same round however the tasks are
split; a seed is a multiple of 1000 in `w`. The configuration is `(b,
s, e, w, check, dq, reflect, n)`; `dq` is the tokens a diagnosis
writes. `n` is a context limit in failed tasks (0: none). With one, a
diagnosis reads every failed task of the round (its trajectory, `dq`
tokens each), and a learner with more failed tasks than `n` is
overloaded: a diagnosis is wrong one time in `e n / failed` (at least
2) instead of one in `e`. A single learner carries all its failures in
its context; a leaf carries only its own.
If the repository holds the harness's record of what the work asks
(Knowledge's `a_sked`: kind 6 entries, a term and how many tasks of the
work ask it), the failures the work asks most about are diagnosed
first: each term's first failed task before any second (one edit may
fix both), and within that the failures whose term the work asks most,
ties in turn; the first `b` of them. With no record the order is the
one above.
`reflect` is what a learner remembers of its rejected edits. A
remembered edit is written into the repository as a memory entry (kind
5, key its `s_ignature`, value why: 1 its task did not improve, 2 it
broke a passed task) and is not proposed again while the entry is
active: the diagnosis proposes the next edit that applies.

| `reflect` | Remembered |
| --------- | ---------- |
| 0 | nothing |
| 1 | every rejected edit, for good (an edit rejected for the moment stays refused) |
| 2 | only edits that broke a passed task, for good |
| 3 | only edits whose task did not improve, for good |
| 4 | every rejected edit, until an edit is kept (the repository has changed; the memory is retired) | Tokens are priced
with Knowledge's prices: solving is a composed program per task
(mode 2); a diagnosis reads the prompt and lists the documents answered
and referenced; validation solves every task it checks.

`l_earn` runs `R` rounds and reports a row for the start and one per
round:

| Column | What |
| ------ | ---- |
| 1 | round (0: the start) |
| 2 | learning tasks answered exactly |
| 3 | held-out tasks answered exactly (scored only) |
| 4 | active entries |
| 5 to 8 | edits proposed, kept, rejected, kept that broke a validated task |
| 9 | regressions: learning tasks answered at the round's start and not at its end |
| 10 | tokens spent in the round |

## Split learners

`t_ree` runs epochs. In each, `l_eaves` splits the learning tasks into
`L` leaves by a rule, each leaf learns for `r` rounds from the
repository as it stands on its own tasks (validating on its own
passed tasks), and `m_erge` merges the leaves' learning into it, in
leaf order, by a merge rule. Leaves run side by side: an epoch is `r`
rounds of wall clock. `L` = 1 is a single learner.

| Rule | Leaf by |
| ---- | ------- |
| 1 topic | the concept asked about |
| 2 skill | the practice group (the scope a task needs) |
| 3 failure | what a diagnosis under the repository proposes (a task that passes goes in turn) |
| 4 random | a hash of the task's number |

A tree of depth d and branching b has b ^ d leaves; a key's digits in
base b choose the branch at each level, so the leaves are the keys
modulo L. `m_erge` itself checks nothing: the base entries a child
retired are retired, the active entries it added are added unless
already active (a duplicate), and an added entry another child retired
is a conflict. Each added entry carries its provenance: its source is
the learning task it was learned from (the child's task number mapped
back), its version the repository version the merge makes (the
epoch). The merge rule decides what is kept:

| Merge rule | Kept |
| ---------- | ---- |
| 1 union | everything, unchecked |
| 2 whole | the whole merge, if the regression suite (the learning tasks answered at the epoch's start) still passes; else the parent, and every leaf's learning is lost |
| 3 child by child | each leaf's learning, if the merge so far with it still passes the suite |
| 4 child by child + validation | as 3, the suite also holding the validation tasks answered at the epoch's start |

A check solves the suite; its tokens are counted. A report row per
epoch: epoch, learning tasks answered, held-out answered, active terms
and rules, kept, rejected, regressions over the epoch, stalls (leaf
rounds with a failed task and no edit kept), duplicates, conflicts,
tokens, merges rejected.

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `le:e_dit @` | `Unit -> Int` | an edit with no rows (0 by 6) |
| `K le:a_pply E` | `(...) -> Int -> (...)` | K with edit E |
| `(K, D) le:d_iagnose (task, want, wrong, src, ver)` | `(...) -> (...) -> Int` | the edit a diagnosis proposes for one task (a row of five) with reference want |
| `(K, D) le:e_rrors (T, R)` | `(...) -> (tasks, Int) -> Int` | each task's misses plus extras |
| `i le:s_ubset T` | `Int -> tasks -> tasks` | the tasks numbered i |
| `(prices, K, D) le:t_okens T` | `(...) -> tasks -> Int` | the tokens of solving T, composed |
| `(prices, D, (TL, RL, TV, RV)) le:v_alidate (K, E, f, P, PV)` | `(...) -> (...) -> (Int, Int, Int)` | (keep, passed tasks broken, tokens) |
| `(D, prices, config) le:r_ound (K, i, (TL, RL, TV, RV))` | `(...) -> (...) -> ((...), Int)` | one round: K after, and (proposed, kept, rejected, kept that broke, tokens) |
| `le:s_ignature E` | `Int -> Int` | an edit as one number (its first two rows) |
| `le:m_emory K` | `(...) -> Int` | active memory entries (rejected edits) |
| `(rule, L, K, D) le:l_eaves (TL, RL)` | `(...) -> (tasks, Int) -> Int` | each learning task's leaf, 1 to L |
| `(K0, Km) le:m_erge (Kc, ids, ver)` | `(...) -> (...) -> ((...), Int)` | a child's learning merged into Km, with provenance: Km after, (duplicates, conflicts) |
| `(D, prices, config, (rule, L, E, r, mr)) le:t_ree (K, (TL, RL, TV, RV), (TH, RH))` | `(...) -> (...) -> ((...), Int)` | split learners for E epochs of r rounds, merged by rule mr: K after, the report |
| `(D, prices, config) le:l_earn (K, R, (TL, RL, TV, RV), (TH, RH))` | `(...) -> (...) -> ((...), Int)` | R rounds: K after, and the report |

The exports' types are pinned in `../tests/types.rgt`.

## Examples

From `../tests/basics.xtl`. Training task 1 with nothing known: the
right diagnosis maps its term (9) and the missed term (7) to concept
3; a wrong one labels them 4:

```
      u:d_x (E0, 1, 0)
1 9 3 1 1 1
1 7 3 1 1 1
      u:d_x (E0, 1, 1)
1 9 4 1 1 1
1 7 4 1 1 1
```

Five rounds of perfect diagnoses, every edit kept: every training and
held-out task answered by round 5, with 23 entries:

```
0  1  4  0 0 0 0 0 0     0
1  2  1  8 4 4 0 0 0 39445
2  7  2 14 4 4 0 0 0 46573
3 15  3 18 3 3 0 0 0 52019
4 32 10 20 2 2 0 0 0 56562
5 36 12 23 3 3 0 0 0 58647
```

## Demos

- [`demos/stall.xtl`](../demos/stall.xtl): how strict validation
  stalls: an early wrong label that nothing exposes, and the correct
  edits it makes break passed tasks, refused.

## Provenance

Written for X_eTaL-RSI (Saga 6), after Recursa's leaf learner. The
diagnosis rules, the edit form, the wrong-diagnosis rule and the
prices are this repository's choices.
