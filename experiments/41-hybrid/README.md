# 41 Hybrid

The harness and the knowledge, each improving the other's learning:
the knowledge choosing what the harness compiles, the harness choosing
what the learner learns first.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver and its compiled tools
([Knowledge](../../libs/Knowledge/docs/README.md)) and scripted
learners ([Learners](../../libs/Learners/docs/README.md)) whose
diagnoses are wrong one time in four by rule, not by a model. Tokens
are priced, not measured.

## Question

In experiment 40, Exo's tools and Recursa's learning ran side by side
without informing each other: their answers added up exactly and their
savings a little more. Does each do better when it reads what the
other knows?

- Knowledge improving the harness: a tool per concept, not per term.
  The repository's term entries say which terms name one concept, so
  one compiled procedure can serve every synonym the repository has
  learned, including a term too rare to earn a tool of its own.
- The harness improving learning: the harness sees the work, the
  learner only its training tasks. The harness records how often the
  work asks each term (Knowledge's `a_sked`, kind 6 entries the solver
  and the prompt never read), and the learner diagnoses first the
  failures whose term the work asks most (Learners' `r_ound`: each
  term's first failure before any second, since one edit may fix both,
  then by how often the work asks it).

## Method

Experiment 40's both, on its stream: 10 batches of 20 new practice
tasks, each done by a call per operation unless a tool serves it; one
epoch of learning (2 rounds of 4 diagnoses on the 36 training tasks,
validated) before each of the first 5 batches; tools compiled before
every batch from the tasks seen so far (general, loaded when called)
and reviewed on change. Every arm has the same learning budget.

| Arm | Tools | Learning |
| --- | ----- | -------- |
| both (experiment 40's) | a tool per term asked by at least 2 tasks seen | failures in turn |
| concept tools | a tool per concept asked by at least 2 tasks seen, for every term the repository maps to it | failures in turn |
| the record | per term | the work's most asked failures first |
| hybrid | per concept | the work's most asked failures first |

A tool no task seen calls (a synonym not yet asked) has nothing to
disagree with in the review: it is kept, unrun. 8 seeds of which
diagnoses are wrong; results summed.

## Run

```bash
just run-exp 41          # the experiment and its checked claims (about 70 seconds)
just test-exp 41         # check its baseline
```

## Results

Summed over the 8 seeds (practice tasks of 1600; held-out of 96,
answered at the end; the first 5 batches, while learning goes on, of
800; tokens in millions):

| Arm | Practice | Served by a tool | Held-out | First 5 batches | Work | Learning | Reviews | All tokens |
| --- | -------- | ---------------- | -------- | --------------- | ---- | -------- | ------- | ---------- |
| both | 73% | 73% | 91% | 61.8% | 4.23 | 8.60 | 5.07 | 17.90 (100%) |
| concept tools | 73% | 83% | 91% | 61.8% | 3.19 | 8.60 | 5.08 | 16.86 (94%) |
| the record | 73% | 73% | 90% | 62.4% | 4.13 | 9.46 | 4.98 | 18.57 (104%) |
| hybrid | 73% | 83% | 90% | 62.4% | 3.20 | 9.46 | 5.01 | 17.67 (99%) |

- Both reproduces experiment 40 exactly (1168 practice, 88 held-out,
  17897718 tokens): checked.
- Knowledge improving the harness pays. Concept tools serve 160 more
  practice tasks (1328 against 1168), cut the work's tokens by a
  quarter and all tokens by 6%, and answer exactly what both answers:
  a general tool runs the repository's own procedure, so more
  coverage costs no accuracy.
- The harness improving learning does not pay here. The record
  answers 5 more tasks of 800 while learning goes on (499 against
  494) and 2 more of 1600 in all, but costs 10% more learning tokens
  (the failures it picks cost more to diagnose and validate) and
  answers 2 fewer held-out tasks (86 against 88). At
  equal tokens it is behind.
- The hybrid answers what the record answers, for 1% fewer tokens
  than both: the concept tools pay for the record's learning.
- The two overlap a little: with the record, concept tools serve 153
  more tasks rather than 160 and save 0.91 million tokens rather than
  1.03.

Six claims are checked by the program (`k:t_est`) and pass.

## Limits

- The work and the training tasks come from one generator, so the
  work's term counts say little that the training tasks did not: the
  record can only reorder failures the learner would reach anyway. A
  world whose work drifts away from its training tasks would test it
  fairly; so would a learner that learns from the work's failures.
- Ordering by how often the work asks alone (without each term's first
  failure first) did worse while the experiment was written (481
  against 494 in the first 5 batches): failures sharing a frequent
  term crowded out others that one edit would not fix. The library
  keeps the better order; the arm is not in the program.
- Tools making validation cheaper (the step's other option) is not
  tried: a tool freezes the repository it was compiled from, so it
  cannot check an edit to that repository.
- An unasked synonym's tool is kept unreviewed; it is safe here only
  because a general tool runs the repository's own procedure.
- One corpus, 200 practice and 12 held-out tasks a seed, 8 seeds.
