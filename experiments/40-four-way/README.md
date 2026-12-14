# 40 Four-way

A fixed system, Exo (an adaptive harness), Recursa (adaptive
knowledge) and both, on one stream of work: do the two improvements
add up, overlap, or get in each other's way?

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver and its compiled tools
([Knowledge](../../libs/Knowledge/docs/README.md)) and scripted
learners ([Learners](../../libs/Learners/docs/README.md)) whose
diagnoses are wrong one time in four by rule, not by a model. Tokens
are priced, not measured.

## Question

Exo (arXiv 2611.00463) improves the harness: tools synthesized from
repeated work. Recursa (arXiv 2611.04035) improves the knowledge: a
repository learned from training tasks. Run on the same work, is the
gain of both the sum of the two (additive), less (redundant), or does
one undo the other (conflict)?

## Method

The work is a stream of 10 batches of 20 new practice tasks (Corpus's
generator, past the 60). A task is a call per operation (Knowledge's
mode 1, the fixed harness) unless a tool serves it. Before each batch:

- Recursa: the learner learns one epoch (2 rounds on the 36 training
  tasks, 4 diagnoses a round, an edit kept if its task improves and no
  passed task breaks), before each of the first 5 batches.
- Exo: a tool is compiled for every term asked by at least 2 of the
  tasks seen so far: the solver's procedure for that term with the
  repository as it stands (experiment 27's general tools, loaded when
  called). A tool is reviewed by the shadow layer, on the seen tasks
  that call it, when it is new or the repository has changed.

| Arm | Learning | Tools |
| --- | -------- | ----- |
| fixed | no | no |
| Exo | no | compiled before every batch, reviewed on change |
| Recursa | yes | no |
| both | yes | compiled before every batch, reviewed on change |
| both, tools kept | yes | compiled once, before batch 2, and kept |
| Exo, every review | no | compiled and all reviewed before every batch |
| both, every review | yes | compiled and all reviewed before every batch |

Every token is counted: the work, the learning, the reviews. 8 seeds
of which diagnoses are wrong; results summed. Additive: the gain of
both over the fixed system equals Exo's gain plus Recursa's.

## Run

```bash
just run-exp 40          # the experiment and its checked claims (about a minute)
just test-exp 40         # check its baseline
```

## Results

Summed over the 8 seeds (practice tasks of 1600; held-out tasks of 96,
answered at the end with the final tools; tokens in millions):

| Arm | Practice | Held-out | Work | Learning | Reviews | All tokens |
| --- | -------- | -------- | ---- | -------- | ------- | ---------- |
| fixed | 10% | 33% | 3.70 | 0 | 0 | 3.70 (100%) |
| Exo | 10% | 33% | 2.10 | 0 | 0.85 | 2.95 (79%) |
| Recursa | 73% | 91% | 11.60 | 8.60 | 0 | 20.19 (545%) |
| both | 73% | 91% | 4.23 | 8.60 | 5.07 | 17.90 (483%) |
| both, tools kept | 59% | 61% | 7.86 | 8.60 | 0.32 | 16.77 (452%) |
| Exo, every review | 10% | 33% | 2.10 | 0 | 14.15 | 16.25 (438%) |
| both, every review | 73% | 91% | 4.23 | 8.60 | 22.86 | 35.68 (963%) |

- Answers add up exactly. Exo's tools change no answer (a general
  tool answers what the repository answers); Recursa's learning takes
  the practice tasks from 10% to 73% and the held-out from 33% to 91%;
  both answer exactly what Recursa answers.
- Tokens more than add up. Exo saves the fixed system 0.75 million
  tokens; tools save Recursa 2.29 million. Learned knowledge makes
  every operation's result longer (more documents found), so a call
  per operation reads more, and a tool saves more. The improvements
  are complementary here, not redundant.
- Knowledge is dear: Recursa costs 5.5 times the fixed system, its
  learning 8.6 million tokens and its work three times the fixed
  work. Both cut that to 4.8 times.
- They conflict when the harness does not follow the knowledge. Tools
  compiled once, after 2 epochs, and kept as learning went on, answer
  59% of the practice tasks and 61% of the held-out ones against 73%
  and 91%: a tool freezes the repository it was compiled from.
- The review decides whether the harness pays. Reviewing a tool only
  when it is new or the repository changed, Exo saves 21%; reviewing
  every tool before every batch, Exo costs 4.4 times the fixed system
  and both twice what both cost with reviews on change.

Six claims are checked by the program (`k:t_est`) and pass.

## Limits

- One world, where knowledge is the only way to answer more: the
  harness here saves cost and cannot raise accuracy. A world where the
  harness also fixes errors (Exo's Workshop has no knowledge gap; the
  firm has no harness gap) would test redundancy more sharply.
- Learning stops after 5 batches and uses training tasks with exact
  references; the work's tasks are never learned from.
- Tools come from experiment 27, with its prices; a call per operation
  is the fixed harness, so a tool saves much more here than against a
  composed program.
- One corpus, 200 practice and 12 held-out tasks a seed, 8 seeds.
