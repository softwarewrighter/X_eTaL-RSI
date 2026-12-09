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

Which diagnoses are wrong depends on a seed; each way runs with seeds
0 to 3 and the results are summed. The 12 held-out tasks are scored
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

Summed over the 4 seeds (training of 144, held-out of 48; every way
starts at 1 training and 4 held-out tasks a seed):

| Way | Training | Held-out | Held-out gain | Regressions | Kept | Rejected | Tokens (thousands) | Entries |
| --- | -------- | -------- | ------------- | ----------- | ---- | -------- | ------------------ | ------- |
| keep all | 128 | 41 | 25 | 43 | 127 | 0 | 2241 | 94 |
| failed task | 141 | 44 | 28 | 8 | 90 | 21 | 2341 | 99 |
| + 4 passed | 141 | 43 | 27 | 7 | 86 | 23 | 2814 | 101 |
| + all passed | 138 | 40 | 24 | 0 | 75 | 46 | 5213 | 98 |
| + validation | 126 | 41 | 25 | 0 | 73 | 74 | 8145 | 95 |

Held-out tasks gained per million tokens: 11, 11, 9, 4, 3.

- With perfect diagnoses and every edit kept, the learner answers all
  36 training and all 12 held-out tasks by round 5, with 23 entries:
  the learner works; the rest is what wrong diagnoses do.
- Keeping every edit is cheapest but unstable: 43 regressions (5% of
  the training tasks answered at a round's start), and with three
  seeds it is still editing at round 10, two of them with regressions
  in that round. It also repairs itself: a wrong
  join shows up as extras on later tasks, and a diagnosis retires it.
- Validating on the failed task alone removes most regressions (8)
  for 4% more tokens and gives the most held-out tasks (44 of 48,
  gain 28). No stricter way does better on held-out.
- Validating on every passed training task removes all regressions,
  at more than twice the tokens, and gains fewer held-out tasks (24).
  Adding the validation tasks rejects the most edits (74) and answers
  the fewest training tasks (126), at 3.6 times the tokens.
- Why strictness stalls (`demos/stall.xtl` in Learners): an early wrong
  diagnosis labels two of concept 8's terms as concept 1. Alone it
  breaks nothing, so every check passes it. Later the correct edits
  for concept 1's own terms would join the two concepts, break up to
  10 passed tasks, and are refused; the wrong label, which nothing
  then exposes, stays. Keeping every edit lets the join happen, which
  exposes it, and it is retired. A validator that only forbids
  regressions protects a latent error.
- Repository size barely separates the ways (94 to 101 entries
  summed, against the 23 a perfect learner needs a seed): wrong
  entries are retired, not removed, and the rest are near duplicates
  under other labels.

Six claims are checked by the program (`k:t_est`) and pass.

## Limits

- The learner and its errors are scripted: one kind of wrong
  diagnosis (a concept's label), at one rate, chosen by a rule. A
  model's errors are of more kinds and not independent of the task.
- One corpus, 4 seeds of which diagnoses are wrong, 10 rounds.
- The validator only forbids regressions; it cannot see a latent
  error, and nothing here tries to (a regression suite that grows, or
  a merge step, is experiment 24's).
- The held-out set is 12 tasks; one task is 8 points.
