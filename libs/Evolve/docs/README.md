# Evolve

The improvement loop as protected mechanism: an optimizer vector that
learns, reviews and swaps a harness's tools as the work goes on.

```
"ev:" u_se< "Evolve"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `ev:` is the
recommended alias. It uses Policy, Journal, Guardian and Memory.

Exo's executor rewrites its own harness as it works. Here the harness
is a [Policy](../../Policy/docs/README.md) tool table and a call budget,
and the optimizer that decides how it is rewritten is data too: an Int
vector

```
o = lo hi k window period
```

tools of `lo` to `hi` ops, the `k` worth the most calls saved, learned
from the journal of the last `window` tasks, a revision after every
`period` batches of work (0: never). An optional sixth number, `idle`,
makes the table a library (`l_ibrary`): the tools just learned are
added to the running ones used in the last `idle` tasks (Policy's
`u_ses`), up to the most tools the Guardian allows; with `idle` 0 or
absent the table is replaced. This library is the fixed interpreter of
that vector. Before a batch that is due it:

1. synthesizes a candidate from the recent journal (Policy's
   `s_ynthesize`); an empty candidate, or one equal to the running
   table, is not proposed;
2. has the [Guardian](../../Guardian/docs/README.md) review it against
   the running policy, its held-out and recent tasks the batch just
   done;
3. records it and the verdict in the append-only history;

and then runs the batch with whatever policy is running. Every token is
counted: production, writing the candidate (only its tools not already
running), the review.

The settings the optimizer cannot change are
`g = (suite, allowed, most, call, per, write, upto)`: the Guardian's
test suite, the ops a tool may hold, the most tools, a model call's
tokens, a tool's tokens in every prompt, the tokens to write one tool,
and the Guardian layers checked (1 is Exo's default, "it builds").

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `g ev:e_volve (o, (T0, b), batches)` | `(...) -> (Int, (Int, Int), c) -> (history, journal, Int)` | batches (n by m by 3) worked and revised: the history, the journal (tasks numbered 1 to n*m) and a report row per batch |
| `o ev:c_andidate (j, L)` | `Int -> (journal, Int) -> Int` | the tool table optimizer o learns from journal j, rows of L ops |
| `i ev:d_ue period` | `Int -> Int -> a` | 1 if a revision comes before batch i |
| `n ev:r_ecent j` | `a -> journal -> journal` | the events of the last n tasks |
| `(g, R, M, read) ev:r_ecursive (o, (T0, b), batches)` | `(...) -> (Int, (Int, Int), c) -> (history, journal, Int)` | as e_volve, the optimizer retuned before every M-th batch by the fixed meta-level; 12 report columns |
| `(g, read) ev:r_emember (o, (T0, b), M0, batches)` | `(...) -> (Int, (Int, Int), record, c) -> (history, journal, record, Int)` | as e_volve, the optimizer reading and writing a [Memory](../../Memory/docs/README.md) record by its seventh number, mode; 9 report columns |
| `g ev:r_eplay (o, (T0, b), batches, P)` | `(...) -> (Int, (Int, Int), c, Int) -> (history, journal, Int)` | as e_volve, the candidate before batch i row i of P, tools recorded from a model (zeros for none), reviewed by the Guardian like any other |
| `(idle, most, j) ev:l_ibrary (new, Ta)` | `(Int, Int, journal) -> (Int, Int) -> Int` | the candidate table: new alone (idle 0), or new then the running tools used in the last idle tasks, without repeats, at most most |
| `ev:k_eys T` | `Int -> Int` | each tool's ops as one number |
| `ev:n_eighbors o` | `a -> a` | o, then the optimizers one step from it, a row each |
| `g ev:p_redict (o, (T, b), batches)` | `(...) -> (Int, (Int, Int), c) -> Int` | the tokens o would spend on batches from policy (T, b) |
| `ev:t_okens report` | `Int -> Int` | production, writing and review tokens in all |

A report row is `verdict version done production writing review`: the
revision before the batch (-1 none proposed, 0 accepted, else the
Guardian layer that failed), the version that ran the batch, its tasks
done and the tokens of each part.

## The meta-level

Group E (plan A5) revises the optimizer vector too, with a meta-level
that is fixed: what improves the optimizer does not improve itself.
`r_ecursive`, before every M-th batch once R batches are done, replays
the last R batches under the running optimizer and each of its
`n_eighbors` (`hi`, `k` and `period` plus or minus 1, `window` plus or
minus 3, within bounds), starting from the running policy, and adopts
the one whose replay (`p_redict`) spends the fewest tokens, the running
one on a tie. The replay calls no model: tools change how many calls a
task takes, never which ops it runs, so it needs only the recorded
ops; it is charged `read` tokens for each journal event of the R
batches, for each optimizer replayed. Its report adds two things to
`e_volve`'s row: the meta-level's read tokens and the optimizer that
ran the batch.

## Memory

Self-improving memory (SIM, arXiv 2611.18856; the
[Memory](../../Memory/docs/README.md) library): `r_emember` is
`e_volve` with the optimizer keeping a record of its attempts, each
filed under the problem it addressed, and reading it before proposing.
A seventh optimizer number, `mode`, says how: 0 none (it is then
`e_volve`), 1 problems only, 2 full, 3 full and blind to the context
(the sixth, `idle`, is then needed). Before a batch that is due:

1. the problem is read from the journal's last task (Memory's
   `p_roblem`) and the record offers a tool for it (`r_ecall`);
2. the offered tool is proposed instead of the freshly synthesized one
   when it saved, the best time it ran, at least the calls a device the
   fresh one is predicted to save on the recent work (in mode 1, which
   keeps no outcomes, whenever one is offered); a recalled tool is not
   written again, its code being in the record;
3. a candidate the record says was rejected for this problem in this
   context is not proposed (verdict -2) and costs no review;
4. the whole record is read, at `read` tokens an attempt.

After the batch the attempt is added: its problem, round, tool,
context (the price of a schema), the calls it was predicted to save,
those it saved in the batch (0 if rejected) and the verdict. Only
optimizers with `k` 1 (one tool a candidate) are recorded faithfully:
an attempt names the candidate's first new tool.

A report row adds three columns to `e_volve`'s six: the read tokens,
where the candidate came from (-1 nothing proposed, 0 synthesized, 1
recalled, 2 skipped by the record) and the problem the batch's last
task posed.

## Replay

A model proposing tools is slow, and its answers vary with its
build and settings, so it is asked once and its answers recorded
(plan A3). `r_eplay` takes them as a table P, a row per batch: the
tool proposed before batch i (its ops, zeros after them, cut to the
table's width), or all zeros when there was none (the model's answer
had no tool in it). The proposal takes the place of the synthesizer's
candidate; the optimizer's period still says when a revision is due,
and the Guardian reviews it like any other, so a tool that delivers
(an op the harness may not automate) is rejected at layer 2 and one
worse than the running policy at layer 5. P with no rows is
`e_volve`. Experiment 10 replays the tools that small local models
proposed.

## Examples

From `../demos/adapt.xtl`: six batches of three tasks, the recipe
shifting from 1 to 2 wood a device at batch 4; three tools of 2 to 8
ops learned from the last 6 tasks before every batch, all six layers
checked:

| Harness | Production | Writing | Review |
| ------- | ---------- | ------- | ------ |
| never revised (period 0) | 148000 | 0 | 0 |
| revised before every batch | 66920 | 12000 | 93800 |

The version running each batch is `1 2 2 2 3 4`: tools accepted before
batch 2, no other accepted until the recipe shifted, a new set accepted
after the first batch of the new recipe and refined once more.

## Demos

- [`demos/adapt.xtl`](../demos/adapt.xtl): a harness adapting to a
  shifted recipe, against the fixed harness.
- [experiment 04](../../../experiments/04-recursive-optimizer/README.md):
  the meta-level against fixed optimizers.
- [Memory's `demos/recall.xtl`](../../Memory/demos/recall.xtl): the
  optimizer with and without a record of its attempts.

## Provenance

Written for X_eTaL-RSI.
