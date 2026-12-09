# Exo

"Exo: An Architecture for Self-Improving Systems at Runtime"
(Krentsel, Ratnasamy, Stoica, Casado, Goyal;
[arXiv 2611.00463](https://arxiv.org/abs/2611.00463), 2026-10-30).

## The paper

A frozen model drives an agent harness (the executor). The harness's
own code, prompts, memory and tools are data the agent may rewrite,
and so is the policy that decides what to rewrite. A protected layer
the agent cannot edit holds an independent guardian that authorizes
replacing the executor, an append-only history, versioned artifacts,
the sandbox and the authority to roll back: policy is evolvable,
mechanism is fixed, as in an exokernel.

Its reported gains are mostly efficiency at unchanged success:
AppWorld cost per held-out task 0.359 to 0.141 dollars at 96.9%;
SREGym diagnosis 81 to 53 seconds; coding cost per issue 0.507 to
0.436 at 100% resolved. Improvement pays only when reused, a smaller
model benefited little, and the default guardian checks only that the
replacement builds.

## Here

The harness is an array program over a fixed op-code set (plan A1),
the guardian has six layers (plan A8), and every cost is counted:

| # | Experiment | Status |
| - | ---------- | ------ |
| 01 | [tool synthesis](../../experiments/01-tool-synthesis/README.md) | done, live |
| 02 | [context optimization](../../experiments/02-context-optimization/README.md) | done |
| 03 | [policy evolution](../../experiments/03-policy-evolution/README.md) | done |
| 04 | [recursive optimizer](../../experiments/04-recursive-optimizer/README.md) | done, live |
| 05 | [specialization cost](../../experiments/05-specialization-cost/README.md) | done, live |
| 06 | [transfer](../../experiments/06-transfer/README.md) | done |
| 07 | [guardian](../../experiments/07-guardian/README.md) | done |
| 08 | incident diagnosis | planned |
| 09 | coding harness | planned |
| 10 | [small models](../../experiments/10-small-models/README.md): real local models propose the tools | done, live |

Exo's two caveats, tested with real proposals (experiment 10): its
capability threshold shows, and moves with compute a token (Ouro-1.4B
proposes nothing usable below its trained 4 loops; Ouro-2.6B is usable
at 2, and saves more at 4); and its default guardian, "it builds",
lets a fluent model's worse tools run (Qwen3-1.7B), where the layered
guardian keeps them out at a high price in reviews.

The decisions and the full summary are in [plan.md](../plan.md); the
results, hypothesis by hypothesis, in [report.md](../report.md).
