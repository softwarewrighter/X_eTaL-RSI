# Recursa

Zhu, Lin, Shi, Lin, Zhou (Alibaba), "Recursa: Toward Recursively
Self-Improving Foundation Model Systems"
([arXiv 2611.04035](https://arxiv.org/abs/2611.04035), 2026-11-02).

## The paper

A foundation model system meets a domain its training did not cover.
Recursa adapts by learning a knowledge repository, not weights: its
instructions, skills (procedures loaded on demand) and memory
(reflections on past tasks and on past learning). The same model
solves tasks and learns; no stronger model writes the revisions.

It closes two gaps:
- **The knowledge gap** (it does not know the domain): bootstrapping
  maps the domain's materials into navigation skills and practices on
  tasks it generates from them.
- **The behavior gap** (it knows, but applies it wrongly): recursive
  self-improvement. A leaf learner loops solve, diagnose, edit,
  validate (re-solve the failed tasks and a sample of passed ones;
  keep an edit only if it fixes failures without regressions). A
  parent learner splits the training tasks among child learners (by
  topic, failure, skill or tool), merges their revisions (removing
  duplicates, reconciling conflicts), reflects on their learning
  traces, and splits again.

Its harness is code-based: the model writes actions for a persistent
REPL, intermediate results stay in variables, only selected output
enters the context, and the full history is an append-only event log
queried in code.

**Results** (Harvey LAB Firm Knowledge: a fictional law firm of 9,288
files; 150 training and 100 held-out tasks; long answers scored per
rubric criterion by a stronger judge model, Qwen3.8-Max):

| Model | No learning | Bootstrap | Single learner | Multi-learner |
| ----- | ----------- | --------- | -------------- | ------------- |
| DeepSeek-V4.1-Flash, held-out all-pass | 30.0% | 33.0% | 43.0% | 55.0% |
| Qwen3.8-Flash, held-out all-pass | 35.0% | 34.0% | 37.0% | 46.0% |

- The harness alone beat the published agents on the same model.
- Bootstrapping cut turns and input tokens by a fifth to a quarter and
  barely moved accuracy: knowledge of the domain mostly saves search.
- A single learner on all training tasks did much worse than split
  learners, and with Qwen3.8-Flash fell below the bootstrap on the
  training tasks.
- Learned judgment: searching by meaning (a concept under several
  names) and applying the right rule for what belongs in an answer.

Only the knowledge repository is learned; the harness and the model
stay fixed (learning them is the paper's future work).

## How it relates to the others here

Exo improves how a system works (its harness, cheaper work); Recursa
improves what it knows and how it applies it (more tasks right). SIM
is a memory for an Exo-style optimizer; Recursa's memory holds a
learner's reflections. All three keep the model fixed, validate a
change before keeping it, and keep an append-only history, so the
shared libraries (Journal, Guardian, Econ, Memory) serve all three.

## Here (experiments 20 to 27 done; Saga 7 in progress)

The analysis this plan follows, a conversation proposing experiments
and keeping both papers in one repository, is
[docs/research2.pdf](../research2.pdf) (archival, not normative).

The Workshop has no knowledge gap: every route can be read from the
work. Recursa needs a domain of documents: here a deterministic one
([Corpus](../../libs/Corpus/docs/README.md)), a fictional firm as arrays: matters with practice groups,
documents with types, dates, versions that supersede each other, and
concepts written under several terms, with tasks whose exact answer
sets are computed from the corpus (no judge model). Its errors are the
paper's: a search for the literal term misses its synonyms; scope read
from keywords rather than from the practice group; a superseded version
taken for the current one.

The solver is scripted, and what it does depends on the knowledge
repository, which is data (plan A1): term-to-concept entries,
inclusion rules, a navigation index, each with its source and the
version that added it ([Knowledge](../../libs/Knowledge/docs/README.md)).
Learners are fixed code that edits that data
([Learners](../../libs/Learners/docs/README.md)): a diagnosis from a
training task's reference, wrong one time in four by rule; validation
on the failed task and passed tasks; split learners and their merges.
Held-out tasks are only scored.

| # | Experiment | Question |
| - | ---------- | -------- |
| 20 | [harness](../../experiments/20-harness/README.md) | do composed programs keep the context smaller than one call per operation? Yes: a fifth of the input tokens; and the synonyms alone answer fewer held-out tasks than nothing |
| 21 | [bootstrap](../../experiments/21-bootstrap/README.md) | does a navigation index cut search cost, and does it change accuracy? It halves what searches list and changes no answer (as the paper), but the tokens barely move; an index read off the keywords undoes learned scope |
| 22 | [single learner](../../experiments/22-learner/README.md) | does solve, diagnose, edit, validate raise held-out success, and what does validation cost? From 4 to 10 or 11 of 12; stricter validation removes regressions at up to 3.4 times the tokens and does not move held-out success; the strictest stalls on a latent error |
| 23 | [split learners](../../experiments/23-multi/README.md) | do split learners beat one? Not here (not reproduced): faster early, no better at 10 rounds or at equal tokens; duplicates grow with the leaves; reflection that never forgets hurts |
| 24 | [merge](../../experiments/24-merge/README.md) | what does each merge rule keep and lose? A regression suite stops every regression; checking the whole merge is worst; child by child pays with many small leaves, loses with two large ones. [Live page](https://softwarewrighter.github.io/X_eTaL-RSI/24-merge/) |
| 25 | [context limit](../../experiments/25-context/README.md) | do split learners pay when one learner cannot hold every failure? With no limit, no (23 again); under any limit, yes, at equal rounds and tokens; the tighter the limit, the more leaves it takes. The overload is a rule chosen here |
| 26 | [learning to learn](../../experiments/26-learning/README.md) | do memories of past learning make later rounds cheaper or better? Cheaper, not better: remembering refused edits for good hurts only through edits whose task did not improve; forgetting once an edit is kept answers as much for 5% fewer tokens; at equal tokens no memory answers more |
| 27 | [knowledge compilation](../../experiments/27-compile/README.md) | does a recurring learned procedure, made a tool, cut cost without losing success? Only a little: a composed program already saves most; loaded when called a tool saves about 5% (in every prompt it costs 19% more); general tools transfer, specific ones do not; tools left behind by learning go stale, and a review catches most |
| 28 | [X_eTaL coding](../../experiments/28-xetal-coding/README.md) | does a learner stop repeating a class of mistakes on unseen programs, with the compiler and tests as feedback? Not with its own lessons: a real small model (Qwen3-1.7B, recorded and replayed) writes generic, partly wrong ones and passes the same 4 of 12 held-out tasks; asked for checked examples, it writes none the compiler accepts. Rules compiled from the errors met do stop the class: syntax errors 15 to 1, passes 4 to 6, at 45% longer prompts |
| 40 | [four-way](../../experiments/40-four-way/README.md) | fixed, Exo (adaptive harness), Recursa (adaptive knowledge) and both, on one stream of work: answers add up exactly (the harness changes none), tokens more than add up (tools save more on learned knowledge), and they conflict when tools are not compiled again as the knowledge changes |
| 41 | hybrid | each improving the other's learning (Saga 7) |

**Not reproduced:** a model writing skills and reflections in prose,
noisy feedback from a judge model, real parallelism, and a context
limit measured from a model (experiment 25's is a rule). Diagnosis here is exact except for one kind of wrong
diagnosis added on purpose. A model-backed variant uses the recorded
real-model harness of Saga 3.
