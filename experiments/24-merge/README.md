# 24 Merge

Merging split learners' revisions as its own step: union against
merges checked behind a regression suite, and what each keeps and
loses.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver ([Knowledge](../../libs/Knowledge/docs/README.md))
and scripted learners ([Learners](../../libs/Learners/docs/README.md))
whose diagnoses are wrong one time in four by rule, not by a model.
Tokens are priced, not measured.

## Question

Split learners learn side by side and their learning is merged into
the parent repository. Experiment 23 merged by union, unchecked:
merges regressed and conflicted. Does a regression suite (the training
tasks the parent answered before the leaves learned) catch the merges
that undo a gain, and what does checking cost in learning lost and in
tokens? Is it better to check the whole merge or each child?

## Method

Two trees from experiment 23: 2 leaves by topic (its most conflicted)
and 8 leaves at random (its most duplicated). Each learns from nothing
on the 36 training tasks for 5 epochs of 2 rounds; leaves validate
their own edits on their own passed tasks, as there. Four merge rules:

| Rule | Kept |
| ---- | ---- |
| union | everything, unchecked |
| whole | the whole merge, if no suite task fails; else the parent (every leaf's learning that epoch lost) |
| child by child | each leaf's learning, if the merge so far with it passes the suite |
| child by child + validation | as child by child, the suite also holding the validation tasks answered at the epoch's start |

A check solves the suite (its tokens counted). Every merged entry
carries its source (the training task it was learned from) and its
version (the epoch whose merge added it). 8 seeds of which diagnoses
are wrong; results summed.

## Run

```bash
just run-exp 24          # the experiment and its checked claims (about 90 seconds)
just test-exp 24         # check its baseline
```

## Live page

[Recursa's learners in the browser](https://softwarewrighter.github.io/X_eTaL-RSI/24-merge/)
(`web/`): one seed at a time, with the leaves, the split, the merge
rule, how a leaf validates, how often a diagnosis is wrong, and
reflection as settings; tasks answered epoch by epoch, what the leaves
did and wasted, and the repository they built, each entry with the
training task it was learned from and the epoch that added it, wrong
joins lit. Its program is shown and is the one it runs; `web/tests`
checks it against this experiment's seed-0 runs.

```bash
just pages 24            # build it into pages/24-merge/
just browser-check 24    # X_eTaL ran in headless Chrome
```

## Results

Summed over the 8 seeds (training of 288, held-out of 96):

| Tree | Rule | Training | Held-out | Regressions | Merges rejected | Duplicates | Conflicts | Tokens, % of union |
| ---- | ---- | -------- | -------- | ----------- | --------------- | ---------- | --------- | ------------------ |
| 2 by topic | union | 285 | 86 | 33 | 0 | 8 | 25 | 100 |
| | whole | 190 | 63 | 0 | 29 | 8 | 6 | 153 |
| | child by child | 225 | 73 | 0 | 34 | 8 | 2 | 152 |
| | + validation | 246 | 82 | 0 | 28 | 8 | 2 | 158 |
| 8 at random | union | 280 | 84 | 23 | 0 | 242 | 35 | 100 |
| | whole | 230 | 71 | 0 | 22 | 212 | 1 | 142 |
| | child by child | 282 | 87 | 0 | 20 | 213 | 7 | 289 |
| | + validation | 284 | 87 | 0 | 21 | 210 | 10 | 355 |

- The suite does what it is for: no checked merge regresses (by
  construction, since a regression is a suite task failing), where
  union regressed 33 and 23 times.
- Checking the whole merge is the worst rule with either tree (63 and
  71 held-out): one leaf's bad edit throws away every leaf's learning
  for the epoch.
- With 8 small leaves, checking child by child pays in success: 87
  held-out against union's 84, no regressions, and fewer conflicts;
  it costs 2.9 times union's tokens (3.6 with the validation tasks),
  since the suite is solved once per leaf.
- With 2 large leaves, every check loses to union (73 and 82 against
  86). A refused leaf is half of all that was learned that epoch, and
  the split by topic gives the same leaf the same tasks every epoch:
  the same leaf is refused again (34 of 80 leaf merges under child by
  child). Union's regressions are repaired in later epochs instead.
- Adding the validation tasks to the suite helps with 2 leaves (82
  against 73) and changes little with 8.
- Duplicates are untouched by any rule (a duplicate is dropped at the
  merge either way); they are wasted diagnosis, the price of leaves
  that do not know what their siblings learn.

Seven claims are checked by the program (`k:t_est`) and pass.

## Limits

- A rejected leaf's learning is dropped whole; a merge that keeps the
  part of it that passes (entry by entry) is not tried.
- The suite only forbids regressions on tasks already answered: it
  cannot see a latent error (experiment 22's stall), and it refuses a
  correct edit that breaks a task passed by accident.
- Leaves are assigned the same tasks every epoch (a split by topic or
  by a hash of the task's number); a reshuffle is not tried.
- One corpus, 8 seeds, 5 epochs; one held-out task is about 1 point of
  96.
