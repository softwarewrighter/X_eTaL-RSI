# 23 Split learners

One learner against many: split learners by split rule and by tree
shape, at equal rounds and at equal tokens, with stalls, duplicated
work and merge conflicts counted, and reflection into memory.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver ([Knowledge](../../libs/Knowledge/docs/README.md))
and scripted learners ([Learners](../../libs/Learners/docs/README.md))
whose diagnoses are wrong one time in four by rule, not by a model.
Tokens are priced, not measured.

## Question

Recursa (arXiv 2611.04035) splits its learning tasks among child
learners that learn side by side, and merges what they learn; it
reports split learners well above a single one. Do they beat one
learner here, in the same rounds and for the same tokens? How should
the tasks be split, and how many leaves? What do the leaves waste, and
what does reflection (remembering rejected edits) change?

## Method

Every arm learns from nothing on the 36 training tasks for 5 epochs of
2 rounds: 10 rounds of wall clock, the leaves of an epoch running side
by side. In an epoch each leaf learns from the repository as it stands,
on its own tasks: 4 diagnoses a round, an edit kept if its task
improves and none of the leaf's own passed tasks breaks. Then the
leaves' learning is merged by union, unchecked (experiment 24 checks
merges).

| Arm | Leaves | Split by |
| --- | ------ | -------- |
| single | 1 | |
| topic | 2 | the concept asked about |
| skill | 2 | the practice group (the scope a task needs) |
| failure | 2 | what a diagnosis proposes for the task now |
| random | 2, 3, 4, 8, 27 | a hash (trees of depth 1 to 3, branching 2 or 3) |
| single + reflection | 1 | a rejected edit remembered, never proposed again |
| 4 random + reflection | 4 | |

With union merges a tree is its leaves (the levels would matter once
merges are checked), so the tree shapes are the leaf counts 2 (1 level
of 2), 3 (1 of 3), 4 (2 of 2), 8 (3 of 2) and 27 (3 of 3). Each arm
runs with 8 seeds of which diagnoses are wrong (the same task is wrong
in the same round however the tasks are split); results are summed.
Equal tokens: the single learner's held-out score once it has spent
what an arm spent.

## Run

```bash
just run-exp 23          # the experiment and its checked claims (about 2 minutes)
just test-exp 23         # check its baseline
```

## Results

Summed over the 8 seeds (training of 288, held-out of 96; every arm
starts at 8 training and 32 held-out tasks):

| Arm | Training after 2 rounds | Training | Held-out | Regressions | Stalls | Duplicates | Conflicts | Tokens, % of single |
| --- | ----------------------- | -------- | -------- | ----------- | ------ | ---------- | --------- | ------------------- |
| single | 21 | 283 | 88 | 0 | 9 | 0 | 0 | 100 |
| topic, 2 | 167 | 285 | 86 | 33 | 10 | 8 | 25 | 94 |
| skill, 2 | 182 | 278 | 82 | 7 | 31 | 38 | 6 | 98 |
| failure, 2 | 93 | 283 | 88 | 2 | 22 | 1 | 2 | 95 |
| random, 2 | 157 | 271 | 86 | 12 | 21 | 37 | 17 | 118 |
| random, 3 | 181 | 279 | 85 | 21 | 16 | 74 | 22 | 98 |
| random, 4 | 209 | 280 | 86 | 27 | 26 | 124 | 19 | 90 |
| random, 8 | 212 | 280 | 84 | 23 | 17 | 242 | 35 | 81 |
| random, 27 | 180 | 272 | 85 | 46 | 63 | 321 | 56 | 79 |
| single + reflection | 21 | 251 | 79 | 0 | 14 | 0 | 0 | 89 |
| random, 4 + reflection | 209 | 273 | 85 | 26 | 52 | 113 | 19 | 83 |

The single learner, given each arm's tokens, answers 87 or 88 of 96
held-out tasks.

- Split learners do not beat one learner here. At equal rounds none
  answers more held-out tasks (82 to 88 against 88), and at equal
  tokens the single learner answers at least as many as each. This is
  not the paper's result.
- They are faster early. After 2 rounds every random tree of 3 or more
  leaves answers about 9 times as many training tasks as one learner
  (180 to 212 against 21): each leaf diagnoses 4 failures a round, so
  L leaves diagnose 4 L. The single learner catches up (in seed 0 by
  round 8): with 36 tasks, one learner is not short of rounds.
- They waste work. Duplicates (an edit two leaves both learned) grow
  with the leaves: 37, 124, 242, 321 for 2, 4, 8, 27. Unchecked merges
  regress (every split arm has regressions, the single learner none)
  and conflict (an entry one leaf retired, another added). 27 leaves
  stall the most (63 leaf rounds with a failure and no edit kept): a
  leaf of one or two tasks has little to learn from.
- They spend less, mostly. A leaf validates only on its own passed
  tasks, so validation, the largest cost, shrinks as the leaves grow:
  8 leaves spend 81% of the single learner's tokens, 27 leaves 79%.
  Two random leaves are the exception (118%).
- How to split: by failure barely splits (early on nearly every task
  needs a term joined, so one leaf gets almost all of them), and so it
  behaves like one learner: the fewest regressions and duplicates, the
  same held-out score. Skill (practice group) stalls most among the
  2-leaf splits; topic regresses most.
- Reflection that never forgets costs a single learner 32 training
  tasks and 9 held-out ones, for 11% fewer tokens: an edit rejected for
  the moment (its task did not improve yet) is never proposed again.
  With 4 leaves it changes little.

Seven claims are checked by the program (`k:t_est`) and pass.

## Limits

- What makes split learners pay in the paper, a model's context too
  small for all the failures at once, is not modeled: a scripted
  learner reads any number of tasks. Here they gain only speed.
  Experiment 25 adds a context limit, and under one splitting pays.
- Union merges check nothing; experiment 24 checks them against a
  regression suite.
- Reflection is the simplest memory (rejected edits, forever); a
  memory that expires or records why is not tried.
- One corpus, 36 training and 12 held-out tasks, 8 seeds, 10 rounds;
  one held-out task is about 1 point of 96.
