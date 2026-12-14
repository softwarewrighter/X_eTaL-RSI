# 27 Knowledge compilation

A procedure the solver keeps repeating, compiled into a tool, as Exo
synthesizes tools from repeated work: what it saves against composed
programs and against one call per operation, when it pays, how well it
transfers to new tasks, and what reviewing it catches.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver and its compiled tools
([Knowledge](../../libs/Knowledge/docs/README.md)) and scripted
learners ([Learners](../../libs/Learners/docs/README.md)) whose
diagnoses are wrong one time in four by rule, not by a model. Tokens
are priced, not measured.

## Question

Once a learner has learned a repository, the solver answers every task
by the same few steps for its term: search the term and its synonyms,
scope, version, type. Compiled into a tool, the steps are no longer
written for each task. Does that pay? Against what? Does a tool
compiled from training tasks answer new tasks as the repository does,
and does a review catch the tools that do not, including tools left
behind as learning goes on?

## Method

One learner learns as in experiment 23 (5 epochs of 2 rounds, 4
diagnoses a round, an edit kept if its task improves and no passed
task breaks). Then a tool is compiled for every term asked by at least
2 of the 36 training tasks: the solver's procedure for that term,
frozen with the repository as it stands. A model calls a tool with the
task, writing the call (40 tokens) instead of the composed program (40
tokens plus 15 an operation, written and then read). A tool's
description costs two entries' price (20 tokens). A general tool takes
the task's practice group and type as arguments; a specific one keeps
those of the training task it came from. The review is a shadow layer,
as the Guardian's: each tool runs beside the solver on every training
task that would call it, and it is kept only if every answer agrees.

The work: 200 new practice tasks (Corpus's generator, past the 60) and
the 12 held-out tasks.

| Arm | Tools |
| --- | ----- |
| composed | none: a composed program a task (Knowledge's mode 2) |
| a call per operation | none: every operation a call (mode 1) |
| general, every prompt | general tools, reviewed, every prompt carrying every tool |
| general, when called | general tools, reviewed, a tool's description loaded only for a task that calls it |
| specific, reviewed | specific tools, reviewed, when called |
| specific, unreviewed | specific tools, unreviewed, when called |
| stale | general tools compiled after 2 epochs, reviewed then, used at the end |
| stale, reviewed again | the same, reviewed again against the final repository |

8 seeds of which diagnoses are wrong; results summed.

## Run

```bash
just run-exp 27          # the experiment and its checked claims (about 20 seconds)
just test-exp 27         # check its baseline
```

## Results

Summed over the 8 seeds (practice tasks of 1600, held-out of 96;
tokens are the practice tasks', review tokens apart):

| Arm | Practice | Held-out | Tokens | Tool calls | Tools | Rejected | Review tokens |
| --- | -------- | -------- | ------ | ---------- | ----- | -------- | ------------- |
| composed | 86% | 91% | 100% | 0 | 0 | 0 | 0 |
| a call per operation | 86% | 91% | 483% | 0 | 0 | 0 | 0 |
| general, every prompt | 86% | 91% | 119% | 824 | 80 | 0 | 706650 |
| general, when called | 86% | 91% | 95% | 824 | 80 | 0 | 706650 |
| specific, reviewed | 86% | 91% | 99% | 16 | 8 | 72 | 704493 |
| specific, unreviewed | 44% | 63% | 94% | 824 | 80 | 0 | 0 |
| stale | 58% | 72% | 95% | 824 | 80 | 0 | 639438 |
| stale, reviewed again | 83% | 86% | 98% | 252 | 23 | 57 | 1335162 |

(100% of tokens is 2.61 million.)

- Against one call per operation a composed program already costs a
  fifth (experiment 20 again). A compiled tool saves only what is left,
  the program written and read: about 5%.
- Where the tools are listed decides whether they pay. Carried in every
  prompt, 10 tools a seed cost each task 400 tokens and save a calling
  task about 120: tools cost 19% more than no tools. Loaded only for
  the task that calls one, they cost 5% less.
- The review costs more than the tools save on this much work: 88
  thousand tokens a seed against 13 thousand saved on 200 tasks. It
  pays back after about 1300 tasks.
- General tools pass review and answer exactly what the repository
  answers, on new practice tasks and held-out ones: the procedure
  transfers because the task's group and type are arguments.
- Specific tools do not transfer. Unreviewed, they answer 44% of the
  practice tasks against 86%: a tool scoped to one practice group
  answers another group's task with the wrong scope. Review rejects 72
  of 80, and with the 8 left the answers are the repository's.
- Tools go stale. Compiled after 2 epochs and left as learning went on,
  they answer 58% of the practice tasks: they keep the repository of
  epoch 2, wrong labels and missing terms included. Reviewed again at
  the end, 57 of 80 are rejected and the answers come back to 83%, not
  86%: the shadow check runs only the training tasks, and a tool that
  agrees on those can still differ on a new task's group or type.

Six claims are checked by the program (`k:t_est`) and pass.

## Limits

- The prices decide the size of the saving: a composed program here is
  short (15 tokens an operation), and a tool's description is two
  entries. Longer programs or shorter descriptions favor tools.
- Tools are compiled once, after learning; recompiling as the
  repository changes (the Guardian reviewing every change) would cost a
  review each time.
- The router that loads a tool by the task's term is exact; a model
  choosing among tools could choose wrongly.
- One corpus, 200 practice and 12 held-out tasks a seed, 8 seeds.
