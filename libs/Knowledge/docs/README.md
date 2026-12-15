# Knowledge

A knowledge repository as columns, and the scripted solver that reads
it.

```
"kn:" u_se< "Knowledge"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `kn:` is the
recommended alias. It uses [Corpus](../../Corpus/docs/README.md).

Recursa (arXiv 2611.04035) learns a knowledge repository, not weights:
instructions, skills and memory, in prose, read by the model at every
step. Here the repository is data (plan A1): six Int columns of one
length, an entry a row,

```
kind  key  value  source  version  status
```

| Column | What |
| ------ | ---- |
| kind | 1 a term, 2 a rule, 3 an index line from the engagement records, 4 an index line read off the documents' keywords, 5 a learner's memory (Learners), 6 the harness's record of what the work asks |
| key | a term: the term; a record: the term asked; a rule: its number; an index line: a practice group |
| value | a term: the concept it names; a rule: 1 on, 0 off; kind 3: a matter of the group; kind 4: a document listed under the group; kind 6: how many tasks of the work ask the term |
| source | the task the entry was learned from (0: given) |
| version | the repository version that added it |
| status | 1 active, 0 retired (nothing is removed) |

| Rule | When on |
| ---- | ------- |
| 1 | scope is the matter's practice group (the engagement record), not the group a document's keywords name |
| 2 | only current versions: a superseded document is left out |

The solver is fixed code over Corpus's firm. What it searches for and
what it keeps depend only on the active entries:

0. with an index (kind 3 or 4), a read of its lines for the task's
   group; every search after it is only within the matters or
   documents those lines list;
1. a search for the task's term, and for every term an entry maps to
   the same concept (one search each);
2. a scope filter, by practice group if rule 1 is on, else by
   keywords;
3. a version filter, only if rule 2 is on;
4. a type filter, only if the task names a type.

Its trace is the size of each operation's result, in order. With no
entries it falls into all three of Corpus's traps; with the 26 given
entries (`g_iven`: the 24 terms and both rules) it answers every task
exactly.

What it costs is priced, not measured: `prices` is (prompt, entry,
call, listed, answered, step), the tokens of a prompt's base, of each
active entry in it, of a call, of a document listed in a result, of a
document named in the answer, of an operation in a composed program.
An index is not in the prompt (only terms and rules are, `p_rompt`): it
is read, a group at a time, as an operation. `r_egistry` and
`s_urface` bootstrap the two indexes from the corpus.

Mode 1, one call per operation (ReAct): every result enters the
context and every turn reads all that came before. Mode 2, a composed
program (Recursa's REPL): one turn writes the program, one reads only
its final result and answers.

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `kn:e_mpty @` | `Unit -> (Int, ... six)` | a repository with no entries |
| `K kn:a_dd row` | `(...) -> Int -> (...)` | K with one entry (six Ints) after its others |
| `kn:s_ize K` | `(...) -> Int` | entries, active or not |
| `kn:a_ctive K` | `(...) -> Int` | active entries |
| `kn:p_rompt K` | `(...) -> Int` | active terms and rules: what the prompt carries |
| `K kn:j_oin E` | `(...) -> (...) -> (...)` | K with E's entries after its own |
| `kn:r_ows K` | `(...) -> Int` | the repository as a matrix, an entry a row |
| `kn:g_iven @` | `Unit -> (...)` | every entry the solver can use: the 24 terms, then rules 1 and 2 |
| `kn:r_egistry D` | `docs -> (...)` | a navigation index from the engagement records: a line per matter under its group (12) |
| `kn:s_urface D` | `docs -> (...)` | an index read off the keywords: a line per document under the group they name (120) |
| `K kn:h_as kind` | `(...) -> Int -> Int` | 1 if an active entry is of that kind |
| `K kn:l_ookup (kind, key)` | `(...) -> (Int, Int) -> Int` | the values of the active entries of that kind under key |
| `K kn:s_earch term` | `(...) -> Int -> Int` | the terms searched when a task names term |
| `K kn:r_ule x` | `(...) -> Int -> Int` | 1 if rule x is on |
| `(K, D) kn:s_olve task` | `(...) -> Int -> (Int, Int)` | the documents answered (1 or 0 each) and the trace |
| `(K, D) kn:a_nswers T` | `(...) -> tasks -> Int` | every task's answer, a row per task (as Corpus's `t_ruth`) |
| `(prices, K) kn:c_ost (mode, trace, n)` | `(...) -> (Int, Int, Int) -> Int` | turns, input tokens, output tokens for one task |
| `(prices, K, D) kn:c_osts (mode, T)` | `(...) -> (Int, tasks) -> Int` | the same for every task, a row each |
| `K kn:c_ompile (T, k, general)` | `(...) -> (tasks, Int, Int) -> tools` | a compiled tool for every term asked by at least `k` tasks of `T` |
| `K kn:c_oncepts (T, k, general)` | `(...) -> (tasks, Int, Int) -> tools` | a tool per concept: for every concept the repository maps the terms of at least `k` tasks of `T` to, a tool for each term it maps there (synonyms not asked included); an unmapped term is its own concept |
| `(tools, K, D) kn:r_un task` | `(...) -> Int -> (Int, Int, Int)` | a task answered by its term's tool if there is one, else by the solver: (got, tool used, trace) |
| `(prices, tools, K, D) kn:w_ork (T, R, all, mode)` | `(...) -> (tasks, Int, Int, Int) -> Int` | every task done with the tools, a task without one solved in `c_ost`'s mode: (answered exactly, tool used, tokens) a row each |
| `(prices, K, D) kn:r_eview (tools, T)` | `(...) -> (tools, tasks) -> (tools, Int)` | the shadow check: the tools whose answers agree with the solver's on every task of `T` that would call them, and (kept, rejected, tokens) (a tool no task of `T` calls is kept, unrun) |
| `K kn:a_sked T` | `(...) -> tasks -> (...)` | the harness's record of what the work `T` asks: K with its earlier records retired and a kind 6 entry per term asked (how many ask it); never read by the solver or the prompt |

The exports' types are pinned in `../tests/types.rgt`.

### Compiled tools

A compiled tool is a procedure the solver keeps repeating, frozen: for
one term, the solver as the repository stood when the tool was
compiled. Tools are `(Ks, (terms, groups, types), general)`: `Ks` the
repository compiled from, a tool per term with the group and type of
the task it came from, and `general` 1 if a tool takes the task's
group and type as arguments (0: a specific tool keeps its own). A model
calls a tool with the task instead of writing the composed program,
writing a call (the call's price) instead of the program. A tool's
description costs two entries' price, in every prompt (`all` 1) or only
in the prompt of a task that calls it (`all` 0, found by the task's
term). `r_eview` is a shadow layer, as the Guardian's: a tool runs
beside the solver on every task that would call it and is kept only if
every answer agrees, each run priced as a composed program.

## Examples

From `../tests/basics.xtl`. Task 1 (concept 3 under its third term,
group 2, any type) with nothing known, then with the given entries:
documents found, then the trace (three searches, then scope, then
versions), then the truth:

```
      w_here g0
82
      t0
4 1
      w_here g1
2 4 16 66 75 82 97
      t1
4 4 4 8 7
      w_here D co:a_nswer task
2 4 16 66 75 82 97
```

With the records' index joined to the given entries, task 1's answer is
the same, the read of group 2's three matters comes first, and the
searches list fewer documents; with the keywords' index, task 3 loses
a document whose keywords name another group:

```
      t3
3 1 4 3 8 7
      w_here g4
78 95 120
      w_here g5
78 95
```

## Demos

- [`demos/solve.xtl`](../demos/solve.xtl): the first eight tasks as
  the repository grows (nothing, the synonyms, the scope rule, the
  version rule): hits, misses, extras and all-pass each.

## Provenance

Written for X_eTaL-RSI (Saga 6), after Recursa's knowledge repository
and harness. The entry kinds, the solver and the prices are this
repository's choices.
