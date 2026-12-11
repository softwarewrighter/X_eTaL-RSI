# 22 Single learner

Solve, diagnose, edit, validate: how much a leaf learner gains on
held-out tasks, and what validating its edits costs and buys.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver ([Knowledge](../../libs/Knowledge/docs/README.md))
and a scripted learner ([Learners](../../libs/Learners/docs/README.md))
whose diagnoses are wrong one time in four by a rule, not by a model.
Tokens are priced, not measured.

## Question

Recursa (arXiv 2611.04035) improves its repository with a learner that
solves the learning tasks, diagnoses failures from their traces, edits
the repository and keeps an edit only if it validates on the failed
tasks and a sample of the passed. How far does such a learner get from
nothing, how much of that carries to held-out tasks, and what does
each way of validating cost and prevent?

## Method

From an empty repository, 10 rounds on the 36 training tasks, 4
diagnoses a round. A diagnosis proposes one edit (retire a wrong
mapping, map two terms to one concept, or turn on a rule); one in four
labels the concept wrongly, which joins two concepts if the label is
another's. Five ways of deciding on an edit:

| Way | An edit is kept if |
| --- | ------------------ |
| keep all | always |
| failed task | its task has fewer errors |
| + 4 passed | and none of 4 passed training tasks (taken in turn) fails |
| + all passed | and no passed training task fails |
| + validation | and no passed task of the 12 validation tasks fails either |

Which diagnoses are wrong is a hash of the task and the round, mixed
with a seed; each way runs with 8 seeds and the results are summed. The 12 held-out tasks are scored
every round and never shown. The learning metrics, reported by every
later experiment: all-pass a round (training and held-out), gain over
the start, regression rate (training tasks answered at a round's start
and not at its end), gain per token, and the repository's size against
its gain. Prices as experiment 20's; a diagnosis writes 300 tokens and
lists the documents answered and referenced.

## Run

```bash
just run-exp 22          # the experiment and its checked claims
just test-exp 22         # check its baseline
```

## Results

Summed over the 8 seeds (training of 288, held-out of 96; every way
starts at 1 training and 4 held-out tasks a seed):

| Way | Training | Held-out | Held-out gain | Regressions | Kept | Rejected | Tokens (thousands) | Tokens, x keep all |
| --- | -------- | -------- | ------------- | ----------- | ---- | -------- | ------------------ | ------------------ |
| keep all | 275 | 82 | 50 | 65 | 227 | 0 | 4499 | 1.0 |
| failed task | 273 | 85 | 53 | 42 | 204 | 45 | 4735 | 1.05 |
| + 4 passed | 280 | 87 | 55 | 20 | 170 | 48 | 5618 | 1.25 |
| + all passed | 282 | 86 | 54 | 0 | 152 | 63 | 9099 | 2.0 |
| + validation | 275 | 83 | 51 | 0 | 150 | 122 | 15393 | 3.4 |

Held-out tasks gained per million tokens: 11, 11, 9, 5, 3. Entries at
the end: 195 to 202 (summed), against the 23 a seed a perfect learner
needs.

- With perfect diagnoses and every edit kept, the learner answers all
  36 training and all 12 held-out tasks by round 5, with 23 entries:
  the learner works; the rest is what wrong diagnoses do.
- What validation reliably buys is fewer regressions: 65, 42, 20,
  then none once every passed training task is checked (a regression
  rate of 4%, 2%, 1%, 0). What it reliably costs is tokens: up to 3.4
  times keeping every edit.
- What it does not reliably buy is held-out success: every way ends
  within 5 of 96 held-out tasks of every other (82 to 87), noise at
  this size. Keeping every edit repairs itself: a wrong join shows up
  as extras on later tasks and a diagnosis retires it.
- The strictest way rejects the most edits (122), and stalls
  (`demos/stall.xtl` in Learners): a wrong diagnosis labels two of
  concept 8's terms as concept 1. Alone it breaks nothing, so every
  check passes it. Later the correct edits for concept 1's own terms
  would join the two concepts, break 8 passed tasks, and are refused;
  the wrong label, which nothing exposes, stays. A validator that only
  forbids regressions protects a latent error.

Six claims are checked by the program (`k:t_est`) and pass.

## Limits

- The learner and its errors are scripted: one kind of wrong
  diagnosis (a concept's label), at one rate, chosen by a rule. A
  model's errors are of more kinds and not independent of the task.
- One corpus, 8 seeds of which diagnoses are wrong, 10 rounds.
- The validator only forbids regressions; it cannot see a latent
  error, and nothing here tries to (a regression suite that grows, or
  a merge step, is experiment 24's).
- The held-out set is 12 tasks; one task is 8 points.
