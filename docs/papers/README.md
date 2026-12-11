# The papers

This repository is a laboratory for recursive self-improvement (RSI) in
X_eTaL: each paper studied here gets its own page, its own experiments
and its own section of the live site, built on shared libraries, so
that papers can be compared on the same workloads and combined.

| Paper | What improves | Experiments | Page |
| ----- | ------------- | ----------- | ---- |
| Exo (arXiv 2611.00463) | the harness: tools, policies, and the optimizer that revises them | 01 to 07, 10 (08, 09 planned) | [exo.md](exo.md) |
| SIM (arXiv 2611.18856) | the optimizer's record of what it tried, carried across a change of work or world | 11 | [sim.md](sim.md) |
| Recursa (arXiv 2611.04035) | the knowledge repository: instructions, skills and memory, learned by recursive learners | 20 to 24 done; 25 to 29 planned (Saga 7) | [recursa.md](recursa.md) |

Comparisons and hybrids of these papers are experiments 40 to 49.

## What belongs here

A paper belongs in this repository when the system it describes
improves its own capabilities from its own experience, with the
model's weights fixed: its harness, its knowledge, its memory, or the
procedure that improves them. Related work goes elsewhere:

| Topic | Repository |
| ----- | ---------- |
| self-improving harnesses, skills, memory, learners, and improvers of these | X_eTaL-RSI |
| changing a model's weights (LoRA and the like) | X_eTaL-fine-tuning |
| neural architectures, recurrent or recursive models, inference algorithms | X_eTaL-ML |
| native capabilities: model APIs, persistence, sandboxes | X_eTaL-extensions |
| general array algorithms and data structures | X_eTaL-libraries |

Not every loop with feedback is RSI: an agent that retries a task, or a
pipeline that a human tunes, improves nothing of its own.

## How a paper is added

1. A page here: the paper, its claims and numbers, what is reproduced,
   what is simulated, and what is left out.
2. A saga in `docs/plan.md`, with its experiments numbered in a range
   of their own (01 to 19 the harness papers, 20 to 29 Recursa, 40 to
   49 comparisons and hybrids; a new paper takes the next free range).
3. Shared libraries are reused before new ones are written; a library
   that only one paper needs is named for what it does, not for the
   paper.
4. Deterministic simulations first; real models after, recorded and
   replayed, so that every result can be checked again.
