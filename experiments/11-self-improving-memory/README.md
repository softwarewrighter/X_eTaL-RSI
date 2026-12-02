# 11 Self-improving memory

An optimizer that keeps a record of what it tried, by problem,
carried to new work and to a new world.

A deterministic simulation on the [Workshop](../../libs/Workshop/docs/README.md)
world (the model is Workshop's expert). It shows how such a record
works and what it costs, not that a model would write or use one.

## Question

SIM (Yu, Xia, Pan et al., "Self-Improvement Memory Enables Continual
Recursive Self-Improvement",
[arXiv 2611.18856](https://arxiv.org/abs/2611.18856)) continues a
harness optimizer after the benchmark or the model changes. Its
optimizer keeps a record of its own edits, each filed under the
recurring problem it addressed, with what the edit was predicted to fix
and what it did fix. With the record, continuing beat carrying the
harness alone by 2.36 points on coding over ten paired runs, and by
3.60 to 11.33 points when the model changed. The record is never
pruned, and the paper warns that an entry judged in one setting can
mislead in another.

Here the question is the same: does a record of attempts make a
continuing optimizer better on new work and in a new world, and what
does keeping and reading it cost?

## Method

The record is [Memory](../../libs/Memory/docs/README.md)'s, read and
written by [Evolve](../../libs/Evolve/docs/README.md)'s `r_emember`.
Each attempt is one row with seven columns:

| Column | What it holds |
| ------ | ------------- |
| problem | the route a device took in the last task (11: one wood and one ore; 21: two wood; 12: two ore; 22: two of each) |
| round | the batch the attempt came before |
| tool | the tool proposed |
| context | the price of a tool's schema in the world where it was judged |
| predicted | calls saved per 100 devices, predicted before review |
| observed | calls saved per 100 devices, measured after the batch it ran in |
| verdict | the Guardian's verdict |

Before each revision the optimizer reads the problem from the journal,
and the record may do two things:
- **Recall:** offer a tool that worked for this problem before. The
  optimizer proposes it instead of a freshly synthesized tool if the old
  tool saved at least as many calls per device as the new one is
  predicted to save. A recalled tool is not written again.
- **Skip:** decline to propose a tool that was rejected for this
  problem in this context. A skipped tool costs no review.

Every revision reads the whole record, at 100 tokens an attempt.

Every arm uses the same optimizer: one tool of 2 to 8 operations,
learned from the last 6 tasks before every batch. A 6-task window
spans a recipe shift, so a harness without memory first learns a
partial tool and only later the whole route. Each candidate is
reviewed by all six [Guardian](../../libs/Guardian/docs/README.md)
layers. Costs:
- a model call: 500 tokens
- a tool's schema in every prompt: 20 tokens (also run at 200 and 2000)
- writing a tool: 1500 tokens

**The source run:** 12 batches of three tasks. Devices take 1 wood and
1 ore, then 2 wood, then 2 ore, four batches each. It runs with full
memory, and ends with one tool (the 2-ore route) and a record of 4
attempts.

**The target run:** 16 batches: 2 wood, 1 of each, 2 of each (a recipe
never seen) and 2 ore, four batches each.

## Arms

| Arm | Starts with | Record | Reads it as |
| --- | ----------- | ------ | ----------- |
| fixed | no tools, never revised | | |
| cold | no tools | none | |
| transfer | the source's tool | none | (the paper's harness transfer) |
| problems | the source's tool | the source's | mode 1: what was tried for each problem, not how it did |
| full | the source's tool | the source's | mode 2: everything, each entry only in the context it was judged in (the paper's full SIM) |
| blind | the source's tool | the source's | mode 3: everything, in any context |
| capped | the source's tool | the source's last 2 attempts | mode 2 |

The paper's problem-only arm keeps less than mode 1: the problems
without their attempts. In this world an optimizer that knows a problem
recurred but not what was tried for it has nothing to act on.

## Run

```bash
just run-exp 11        # the experiment and its checked claims
just show-exp 11       # each statement, then its output
just test-exp 11       # check its baseline
just pages 11          # build its page (web/) into pages/
```

The page, [live](https://softwarewrighter.github.io/X_eTaL-RSI/11-self-improving-memory/),
runs the source and five arms (fixed, cold, transfer, full, blind) in
the browser with the same libraries. Its sliders set the window learned
from, the price of reading an attempt and the source's and target's
worlds; it shows the record, each inherited attempt lit where it
decided a recall.

## Results

### A change of work

The target run at 20 tokens a schema, the source's world. All figures
are tokens:

| Arm | Production | Writing | Review | Reading | All |
| --- | ---------- | ------- | ------ | ------- | --- |
| fixed | 468000 | 0 | 0 | 0 | 468000 |
| cold | 228360 | 9000 | 297000 | 0 | 534360 |
| transfer | 229320 | 9000 | 297960 | 0 | 536280 |
| problems | 219960 | 1500 | 216840 | 9100 | 447400 |
| full | 219960 | 1500 | 216840 | 9100 | 447400 |
| blind | 219960 | 1500 | 216840 | 9100 | 447400 |
| capped | 224640 | 4500 | 255840 | 7000 | 491980 |

Every arm did all 48 tasks in every world.

How the full arm ran, by recipe:
- **Each recipe the source had seen:** after its first batch the
  record recalled the source's route for the problem. That was one
  review, and nothing to write.
- **The new recipe (2 of each):** it learned the route itself, once.

It had 4 candidates reviewed and wrote one tool; the cold start wrote
six. The record grew from 4 attempts to
8, and nothing was removed.

### A change of world

**Learned at 20 tokens a schema, used at 200.** The same target run:

| Arm | All tokens |
| --- | ---------- |
| fixed | 468000 |
| cold | 699600 |
| transfer | 718800 |
| problems | 598600 |
| full | 728900 |
| blind | 598600 |
| capped | 725900 |

**Learned at 2000 tokens a schema, used at 20.** Here the source's
Guardian rejected every route, because each schema cost more than the
route saved. The record holds five rejections, and the harness has no
tools:

| Arm | All tokens |
| --- | ---------- |
| fixed | 468000 |
| cold | 534360 |
| transfer | 534360 |
| problems | 446980 |
| full | 545960 |
| blind | 576240 |
| capped | 541460 |

### Reading the record

The full arm at 20 tokens a schema, with the record read at 100, 1000
and 3000 tokens an attempt, spends 447400, 529300 and 711300 tokens.

### What it shows

- **The record pays on recurring work.** With it, continuing spent 16%
  less than starting cold. Carrying the harness alone saved nothing: the
  source's last tool fit only one of the target's four recipes. This is
  the paper's finding, record over harness, in a world where the
  mechanism can be seen. Recalling a known route saves the lagging
  partial tools, their reviews and the writing.
- **Only the record made revising worth it here.** The fixed harness,
  which never revises, spent less than the cold start and the harness
  transfer. Only the arms with a record beat it, by 4%. At 200 tokens a
  schema no revising arm beat it.
- **What a record saves is mostly reviews.** The full arm's review
  tokens fell by 27% against the cold start. Reviews were the largest
  cost here, as in experiments 03 and 02.
- **Context is a trade, both ways.**
  - Between worlds of 20 and 200 tokens a schema, a route is good at
    either price. The full arm, which uses an entry only in its own
    context, could use none of the record and spent more than starting
    cold. The blind arm spent 14% less than cold.
  - Between worlds of 2000 and 20, the source's verdicts depended on the
    price. The blind arm kept skipping the routes, now worth having, and
    spent about 6% more than the full arm, which kept those rejections in
    their context. This is the paper's retained harm.
  - Which entries depend on the setting is itself knowledge the record
    does not hold.
- **Knowing what was tried, without how it did, matched the full record
  here.** The source's latest attempt for each problem was also its
  best, and mode 1 ignores verdicts, so it reused even the routes
  rejected at 2000. Neither would hold in general. The paper found its
  problem-only arm mixed.
- **Forgetting costs.** A record capped at its last 2 attempts kept the
  routes for 2 wood and 2 ore and lost the one for 1 wood and 1 ore. It
  spent 10% more than the whole record. At 20 tokens a schema, it still beat the cold start.
- **Reading the record has a price, which the paper does not report.**
  At 100 tokens an attempt it is 2% of what the full arm spends. At
  1000 the full arm still beats the cold start, by 1%, but no longer
  the fixed harness. At 3000 the record costs more than it saves.
  The paper's record is read whole every round and never pruned, so
  this price grows with every attempt.

## Limits

- The problem is a number computed from the journal, not a hypothesis a
  model writes. Matching a diagnosis to an entry, which the paper leaves
  to its proposer, is exact here.
- One small world with a few recipes. Recall pays here because recipes
  recur and a route is the whole answer; on work that never recurs, the
  record would be only a reading cost.
- Only optimizers that propose one tool a candidate are recorded
  faithfully, because an attempt names one tool.
- A skip compares only the problem and the context, not the policy that
  was running when the tool was rejected. A tool rejected against one
  running tool could pass against another.
- The record's entries are read at a flat price; the paper's are free
  text whose length varies.
