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
shown) and proposes the first edit that applies:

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

One diagnosis in `e` is wrong (0: none), which ones set by the task's
number, the round's and a seed `w`. The configuration is `(b, s, e, w,
check, dq)`; `dq` is the tokens a diagnosis writes. Tokens are priced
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
