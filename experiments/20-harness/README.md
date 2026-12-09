# 20 Harness

Composed programs against one call per operation: what Recursa's
code-writing harness saves over a ReAct-style agent, on the same
solver and the same answers.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
its 60 tasks and a scripted solver ([Knowledge](../../libs/Knowledge/docs/README.md))
that is as right as its repository lets it be. The model's tokens are
priced, not measured; nothing here is evidence that a model writes
such programs.

## Question

Recursa (arXiv 2611.04035) runs its agents in a persistent REPL: the
model writes code that composes tools, intermediate results stay in
variables, and only what it prints enters the context. A ReAct agent
makes one tool call per operation, and every result enters the
context, read again at every later turn. The paper found its harness
alone a strong baseline. Here: how many turns and input tokens does
each way spend on the same work, and how does that change with what
the repository knows and with how long the results are?

## Method

The solver (Knowledge's `s_olve`) does up to four kinds of operation:
a search for each term it knows names the task's concept, a scope
filter, a version filter (if it knows to) and a type filter (if the
task names one). Its trace is each operation's result size. Both
harnesses run the same solver, so they return the same documents; they
differ in what enters the context.

| Mode | Turns | What enters the context |
| ---- | ----- | ----------------------- |
| a call per operation | one per operation, then one to answer | every result, read again at every later turn |
| a composed program | one to write the program, one to answer | the program and its final result |

Prices (tokens): a prompt 400, each active repository entry 10 in it,
a call 40, a document listed in a result 30 (then 120 and 300, as if
with more of its text), a document named in the answer 3, an operation
in a composed program 15.

| Repository | Entries |
| ---------- | ------- |
| none | 0 |
| synonyms | the 24 terms |
| rules | the 2 rules (practice-group scope, current versions) |
| all | all 26, Knowledge's `g_iven` |

## Run

```bash
just run-exp 20          # the experiment and its checked claims
just test-exp 20         # check its baseline
```

## Results

Tasks answered exactly (either way):

| Repository | Of 60 | Of 12 held-out |
| ---------- | ----- | -------------- |
| none | 7 | 4 |
| synonyms | 9 | 0 |
| rules | 16 | 5 |
| all | 60 | 12 |

The 60 tasks, turns and input tokens:

| Repository | Turns, a call per operation | Turns, composed | Input, a call per operation | Input, composed |
| ---------- | --------------------------- | --------------- | --------------------------- | --------------- |
| none | 214 | 120 | 138430 | 55410 |
| synonyms | 334 | 120 | 373950 | 89430 |
| rules | 274 | 120 | 199060 | 58260 |
| all | 394 | 120 | 484920 | 91740 |

With all 26 entries, as results grow longer:

| A document listed | Input, a call per operation | Input, composed | Ratio |
| ----------------- | --------------------------- | --------------- | ----- |
| 30 tokens | 484920 | 91740 | 5.3 |
| 120 tokens | 1027080 | 107130 | 9.6 |
| 300 tokens | 2111400 | 137910 | 15.3 |

The claims, checked by the program:

1. Part of the knowledge can be worse than none: the synonyms alone
   answer fewer held-out tasks (0) than no entries (4). The wider
   search finds more, and nothing rules out the superseded or
   out-of-scope documents it finds.
2. With no knowledge 7 tasks of 60 are answered exactly; with all 26
   entries, every task.
3. The synonyms alone or the rules alone are not enough.
4. A composed program takes 2 turns a task whatever the repository; a
   call per operation takes more.
5. Knowing the synonyms costs a call per operation turns: one search
   per term.
6. A composed program reads fewer input tokens than a call per
   operation, with every repository.
7. The longer the results, the more a call per operation costs beside
   a composed program.

What it means:

- **Knowledge and harness interact.** The more the repository knows,
  the more operations the solver runs (three searches instead of one,
  a version filter), and a call per operation pays for each one with a
  turn and a result in the context. A composed program pays a few
  tokens an operation. The harness makes knowledge cheaper to use.
- **The saving grows with the results.** Composed, the context holds
  only the final answer; a call per operation carries every
  intermediate list. At 300 tokens a document it reads 15 times as
  much.
- **Learning is not additive.** A repository that knows only the
  synonyms does worse on held-out tasks than one that knows nothing:
  what a learner adds is judged with what is already there, which is
  why Recursa validates every edit (experiment 22).

## Limits

- The solver is scripted: the program a model would write, and its
  mistakes writing it, are not modeled. Both modes return the same
  answers by construction; a real agent might do better or worse in
  either.
- Prices are assumptions; the ratios, not the totals, are the result.
- The REPL's other benefits (retrying a failed step without redoing
  the others, retrieving earlier events from a log) are not modeled.
