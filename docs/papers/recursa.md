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

## Here (planned: Sagas 6 and 7)

The analysis this plan follows, a conversation proposing experiments
and keeping both papers in one repository, is
[docs/research2.pdf](../research2.pdf) (archival, not normative).

The Workshop has no knowledge gap: every route can be read from the
work. Recursa needs a domain of documents. The plan is a deterministic
one, a fictional firm as arrays: matters with practice groups,
documents with types, dates, versions that supersede each other, and
concepts written under several terms, with tasks whose exact answer
sets are computed from the corpus (no judge model). Its errors are the
paper's: a search for the literal term misses its synonyms; scope read
from keywords rather than from the practice group; a superseded version
taken for the current one.

The solver is scripted, and what it does depends on the knowledge
repository, which is data (plan A1): term-to-concept entries,
inclusion rules, a navigation index, each with its source and the
version that added it. Learners are fixed code that edits that data,
validated against held-out tasks by the Guardian.

| # | Experiment | Question |
| - | ---------- | -------- |
| 20 | harness | do composed programs keep the context smaller than one call per operation? |
| 21 | bootstrap | does a navigation index cut search cost, and does it change accuracy? |
| 22 | single learner | does solve, diagnose, edit, validate raise held-out success, and what does validation cost? |
| 23 | multi-learner | do split learners beat one, at equal tokens and equal rounds, and how should the tasks be split (topic, failure, skill, random; depth and branching)? learning waste (stalls, rework) counted |
| 24 | merge | what does each merge rule keep and lose, and does a regression suite catch the merges that undo a child's gains? |
| 25 | learning to learn | do memories of past learning make later rounds cheaper or better? (Saga 7) |
| 26 | knowledge compilation | does a recurring learned procedure, made a tool, cut cost without losing success? (Saga 7) |
| 27 | X_eTaL coding | does a learner stop repeating a class of mistakes on unseen programs, with the compiler and tests as feedback? (Saga 7) |
| 40 | four-way | fixed, Exo (adaptive harness), Recursa (adaptive knowledge) and both, on one workload: additive, redundant or in conflict? (Saga 7) |
| 41 | hybrid | each improving the other's learning (Saga 7) |

**Not reproduced:** a model writing skills and reflections in prose,
noisy feedback from a judge model, and real parallelism. Diagnosis
here is exact unless an experiment adds noise on purpose. A
model-backed variant uses the recorded real-model harness of Saga 3.
