# Memory

The optimizer's record of its attempts by problem: self-improving
memory as data.

```
"mm:" u_se< "Memory"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `mm:` is the
recommended alias. It uses Journal and Policy;
[Evolve](../../Evolve/docs/README.md)'s `r_emember` reads and writes it.

Self-improving memory (SIM; Yu, Xia, Pan et al., "Self-Improvement
Memory Enables Continual Recursive Self-Improvement",
[arXiv 2611.18856](https://arxiv.org/abs/2611.18856)) gives a harness
optimizer a record of its own work: every edit filed under the
recurring problem it addressed, with what it was predicted to fix
before it was evaluated, what it did fix after, and the setting it was
evaluated in. The paper keeps it as JSON with free-text root causes,
read whole by the model every round and never pruned. Here it is data,
as the [Journal](../../Journal/docs/README.md) is: seven Int columns of
one length, a row per attempt,

```
problem  round  key  context  predicted  observed  verdict
```

| Column | What |
| ------ | ---- |
| problem | the problem the attempt addressed: `p_roblem` of the journal before it |
| round | the batch the attempt came before |
| key | the tool proposed, its ops as one number (Evolve's `k_eys`) |
| context | the world it was judged in: here the price of a tool's schema in every prompt |
| predicted | the model calls it was predicted to save on the recent work, per 100 devices made there (`p_redict`), written before the review |
| observed | the calls it saved in the batch it then ran, per 100 devices made (`o_bserved`); 0 if it was rejected |
| verdict | the Guardian's: 0 accepted, else the layer that failed |

A problem is a number read from the journal's last task: the route a
device took there, 10 times the wood gathered per device plus the ore
(11: one of each, 21: two wood, 12: two ore). It is the deterministic
stand-in for the paper's root-cause hypothesis; attempts with equal
problems are one problem's attempts, as the paper merges entries whose
root-cause text is the same. Nothing is ever removed.

Predicted and observed savings are per 100 devices made, so that
batches of different sizes compare.

What an optimizer reads depends on a mode:

| Mode | Name | `r_ecall` offers | `r_ejected` |
| ---- | ---- | ---------------- | ----------- |
| 0 | none | nothing | never |
| 1 | problems only | the latest tool tried for the problem, however it did | never (no verdicts kept) |
| 2 | full | the accepted tool for the problem, judged in this context, that saved the most calls a device (the latest on a tie) | rejected for the problem in this context, never accepted |
| 3 | full, blind to context | as 2, in any context | as 2, in any context |

Mode 1 is the paper's "problem-only memory", mode 2 its "full SIM";
mode 3 tests the paper's warning that an entry judged in one setting
can mislead in another.

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `mm:e_mpty @` | `a -> (Int, Int, Int, Int, Int, Int, Int)` | a record with no attempts |
| `M mm:a_dd row` | `(...) -> Int -> (...)` | M with one attempt (seven Ints) after its others |
| `mm:s_ize M` | `(...) -> Int` | the number of attempts |
| `mm:r_ows M` | `(...) -> Int` | the record as a matrix, an attempt a row |
| `mm:p_roblem j` | `journal -> Int` | the problem the journal's last task poses (0 if nothing was made) |
| `mm:d_evices j` | `journal -> Int` | the devices made in journal j (makes that succeeded) |
| `L mm:r_ow key` | `Int -> Int -> Int` | the tool of L ops with that key, a table of one row |
| `T mm:p_redict j` | `Int -> journal -> Int` | the calls the first tool of T would save on journal j (each occurrence of its ops within a task, overlapping, saves all but one), per 100 devices made there |
| `T mm:o_bserved j` | `Int -> journal -> Int` | the calls the first tool of T saved in journal j (Policy's `u_ses` times its ops but one), per 100 devices made there |
| `(mode, M) mm:r_ecall (p, x)` | `(Int, (...)) -> (Int, Int) -> (Int, Int)` | the tool offered for problem p in context x and the calls it saved, `(0, 0)` if none |
| `(mode, M) mm:r_ejected (p, x, key)` | `(Int, (...)) -> (Int, Int, Int) -> a` | 1 if the record says not to propose that tool for p in x again |

The exports' types are pinned in `../tests/types.rgt`.

## Examples

From `../tests/basics.xtl`: a record of three attempts (savings as
written by hand, not measured), a route for one of each accepted that
saved 4, a route for two wood rejected at layer 5, a better route for
one of each that saved 7:

```
      mm:r_ows M
11 2 23456000 20 6 4 0
21 5 12234560 20 9 0 5
11 8 12345600 20 8 7 0
```

Recall for one of each, modes 0 to 3, at the price the attempts were
judged at (20), then at 200: problems only offers the latest tool
tried; full memory the one that saved most, only in its own context
unless blind to it:

```
      m_ix '{ m -> (k, s) := (m, M) mm:r_ecall (11, 20); k c_at s } m_ap 0 1 2 3
       0 0
12345600 7
12345600 7
12345600 7
      m_ix '{ m -> (k, s) := (m, M) mm:r_ecall (11, 200); k c_at s } m_ap 0 1 2 3
       0 0
12345600 7
       0 0
12345600 7
```

## Demos

- [`demos/recall.xtl`](../demos/recall.xtl): a harness learning one
  tool from the last 6 tasks while the recipe goes from one of each to
  two wood and back, with each memory mode. A 6-task window lags a
  shift: without memory the harness learns a partial tool first, then
  the route. With the full record it learns each route once and, when
  the recipe comes back, recalls the route without writing it again
  (382300 tokens without memory, 335850 with it). Problems only
  recalls the partial tool it tried first, which is already running,
  so it proposes nothing more: it never refines, and spends more in
  production but fewer reviews (282300 here; at this scale reviews are
  the dearest part).

## Provenance

Written for X_eTaL-RSI, after SIM (arXiv 2611.18856).
