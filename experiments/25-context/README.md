# 25 Context limit

Split learners against one learner when a learner's context cannot
hold every failure: how tight the limit must be for splitting to pay,
and how many leaves it then takes.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver ([Knowledge](../../libs/Knowledge/docs/README.md))
and scripted learners ([Learners](../../libs/Learners/docs/README.md))
whose diagnoses are wrong one time in four by rule, more often when a
learner is overloaded, not by a model. Tokens are priced, not
measured.

## Question

Experiment 23 found split learners no better than one learner, at
equal rounds or equal tokens; its learners read any number of tasks.
Recursa's case for splitting is that one learner reading every
failure overflows its context. With a context limit, does splitting
pay, at equal rounds and at equal tokens? How tight must the limit be,
and how many leaves does a tight limit need?

## Method

A learner has a context limit n, counted in failed tasks (Learners'
eighth configuration field). With a limit, a diagnosis reads every
failed task of the round, its trajectory 300 tokens. A learner with
more failed tasks than n is overloaded: a diagnosis is wrong one time
in 4 n / failed (at least 2) instead of one in 4. A single learner
carries all its failures (32 of the 36 training tasks at the start); a
leaf carries only its own. Only how often a diagnosis is wrong changes:
what a wrong diagnosis does (a concept labeled as another) is
experiment 22's.

| Arm | Limits | Leaves |
| --- | ------ | ------ |
| one learner | none, 24, 12, 6 | 1 |
| trees at random | none, 24, 12, 6 | 2, 4, 8 |

Everything else is experiment 23's: from nothing, 5 epochs of 2
rounds, 4 diagnoses a round, an edit kept if its task improves and
none of the leaf's passed tasks breaks, the leaves merged by union.
Each arm runs 8 seeds of which diagnoses are wrong; results are summed.
Equal tokens: the same limit's single learner's held-out score once it
has spent what a tree spent.

## Run

```bash
just run-exp 25          # the experiment and its checked claims (about 3 minutes)
just test-exp 25         # check its baseline
```

## Results

Held-out tasks answered, per cent of 96, summed over the 8 seeds:

| Limit | 1 learner | 2 leaves | 4 leaves | 8 leaves |
| ----- | --------- | -------- | -------- | -------- |
| none | 91 | 89 | 89 | 87 |
| 24 | 84 | 89 | 89 | 87 |
| 12 | 81 | 85 | 89 | 87 |
| 6 | 79 | 81 | 83 | 87 |

The same limit's single learner, at each tree's tokens (per cent of
96), and each tree's tokens over that single learner's:

| Limit | 2 leaves | 4 leaves | 8 leaves | Tokens: 2, 4, 8 leaves |
| ----- | -------- | -------- | -------- | ---------------------- |
| none | 91 | 90 | 90 | 118, 90, 81% |
| 24 | 84 | 82 | 82 | 87, 67, 60% |
| 12 | 81 | 79 | 79 | 94, 70, 62% |
| 6 | 79 | 79 | 79 | 104, 83, 61% |

- With no limit, experiment 23 again: no tree answers more held-out
  tasks than one learner.
- Under every limit, splitting pays. Some tree beats one learner at
  equal rounds, and every tree beats it at equal tokens. One learner
  falls from 91% to 84, 81 and 79% as the limit tightens; it reads its
  failures at every diagnosis, so it also spends the most (12.2 to
  12.7 million tokens against 8.6 with no limit).
- The tighter the limit, the more leaves it takes. At 24 two leaves (18
  tasks each) are never overloaded and answer as with no limit; at 12
  two are overloaded early (85%) and four are not; at 6 held-out
  answered rises with every doubling, 79, 81, 83 and 87%. Eight leaves
  (4 or 5 tasks each) are never overloaded at these limits and answer
  the same under every one, paying only for reading.
- An overloaded tree wastes most: 4 leaves at limit 6 have 52
  regressions and 67 conflicts (unchecked union merges of wrong
  labels), against 27 and 19 at no limit, and answer only 86% of the
  training tasks.
- So Recursa's split-learner gain appears here exactly when a single
  learner is overloaded, and the waste experiment 23 counted
  (duplicates, regressions, conflicts) is smaller than what overload
  costs.

Seven claims are checked by the program (`k:t_est`) and pass.

## Limits

- The overload is a rule chosen here (more failures than the limit
  raises the wrong rate in proportion, up to one in 2), not measured
  from a model; the experiment shows where splitting pays under that
  rule, not that a model degrades this way. A model might also degrade
  gradually below its limit, or differently in kind (missing a failure
  rather than mislabeling one).
- Reading a failure costs 300 tokens a diagnosis; Recursa's
  trajectories are longer, which would favor the leaves more.
- Merges are unchecked unions, as in experiment 23; experiment 24
  checks them.
- One corpus, 36 training and 12 held-out tasks, 8 seeds, 10 rounds;
  one held-out task is about 1 point of 96.
