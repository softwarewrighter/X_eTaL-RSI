<h1>
  <img src="images/xetal-logo-orange.png" alt="X_eTaL logo" height="60" align="absmiddle">
  X_eTaL-RSI
</h1>

<p align="center">
  <b><a href="https://softwarewrighter.github.io/X_eTaL-RSI/">The live experiments</a></b>
  -- X_eTaL running in your browser (WebAssembly)<br>
  <a href="https://blog.softwarewrighter.com/series/#deep-learning">The Deep Learning blog series</a>
  -- research papers reproduced and analyzed in X_eTaL
</p>

Recursive self-improvement (RSI) in
[X_eTaL](https://github.com/softwarewrighter/X_eTaL), the eXperimental
Extensible Typed Array Language: small, deterministic experiments in
which a system improves the harness it runs in, and then the procedure
by which it improves that harness, without changing a model's weights.

## The papers

This is a laboratory for papers on RSI: each gets its own page, its
own experiments and its own part of the live site, on shared libraries,
so that papers can be compared on the same workloads and combined.

| Paper | What improves | Experiments |
| ----- | ------------- | ----------- |
| [Exo](docs/papers/exo.md) (arXiv 2611.00463) | the harness: tools, policies, and the optimizer that revises them | 01 to 07, 10 |
| [SIM](docs/papers/sim.md) (arXiv 2611.18856) | the optimizer's record of what it tried, carried to new work | 11 |
| [Recursa](docs/papers/recursa.md) (arXiv 2611.04035) | the knowledge repository: instructions, skills, memory, learned by recursive learners | 20 to 27 done; 28 to 29 planned (Saga 7) |

Comparisons and hybrids are experiments 40 to 49.
[docs/papers](docs/papers/README.md) says what belongs here and how a
paper is added.

## The idea

The first architecture studied was Exo ("Exo: An Architecture for
Self-Improving Systems at Runtime", arXiv 2611.00463). A frozen model
drives an agent harness whose code, memory, tools and prompts are data
the agent may rewrite, and so is the policy that decides what to
rewrite. A protected layer the agent cannot change holds an
independent guardian, an append-only history and the authority to roll
back. The gains it reports are mostly efficiency: work done again
costs less because the system has built itself tools and procedures.

The question this repository asks is whether an array language makes
that loop cheaper, clearer and easier to verify:

- a policy is a small array program over a fixed, typed set of
  operations, so rewriting it is array manipulation, and the
  interpreter, the cost meter and the guardian stay out of its reach;
- the execution history is a table, so "which action sequences repeat,
  what do they cost, which fail" is an array expression, not a prompt;
- every change is a diff of a short program, checked by types and
  tests before it runs.

## Experiments

Each experiment runs against a control, with the ablation groups it
can tell apart (baseline, memory, tool learning, self-improving,
recursive), on deterministic simulated workloads. Simulations show
the mechanics of RSI; they are not evidence that a model learns, and
each one says so.

**Exo and SIM:** a harness that improves itself, and an optimizer that
remembers what it tried.

| # | Experiment | Status |
| - | ---------- | ------ |
| 01 | [tool synthesis](experiments/01-tool-synthesis/README.md): repeated action sequences become tools; tools beat hints, short tools transfer | done, [live](https://softwarewrighter.github.io/X_eTaL-RSI/01-tool-synthesis/) |
| 02 | [context optimization](experiments/02-context-optimization/README.md): which tools stay in the prompt; the answer depends on the price of context, and retiring idle tools churns | done |
| 03 | [policy evolution](experiments/03-policy-evolution/README.md): a harness revising its tools as the work shifts; reviews cost more than they save at small scale | done |
| 04 | [recursive optimizer](experiments/04-recursive-optimizer/README.md): an optimizer that edits its own settings rescues a badly tuned one, but tuning matters more | done, [live](https://softwarewrighter.github.io/X_eTaL-RSI/04-recursive-optimizer/) |
| 05 | [specialization cost](experiments/05-specialization-cost/README.md): when improvement pays, and a bounded budget | done, [live](https://softwarewrighter.github.io/X_eTaL-RSI/05-specialization-cost/) |
| 06 | [transfer](experiments/06-transfer/README.md): general tools transfer to near work, specific ones nowhere, nothing to a far family | done |
| 07 | [guardian](experiments/07-guardian/README.md): defective revisions rejected or rolled back; what verifying costs | done |
| 11 | [self-improving memory](experiments/11-self-improving-memory/README.md): an optimizer's record of its attempts, carried to new work and a new world; it pays on recurring work, mostly in reviews, and an entry's context cuts both ways | done, [live](https://softwarewrighter.github.io/X_eTaL-RSI/11-self-improving-memory/) |
| 10 | [small models](experiments/10-small-models/README.md): local models (Ouro, looped; a Qwen3 control) propose the tools, recorded and replayed; Ouro needs its full loop count, the fluent control proposes tools that make things worse, and counting still beats both; sampled, Ouro skips its reasoning and proposes worse tools | done, [live](https://softwarewrighter.github.io/X_eTaL-RSI/10-small-models/) |

**Recursa:** a system that learns what it knows, bootstrapped from a
domain's documents and refined by learners that split, merge and
reflect (planned: a fictional firm's documents, with exact answers).

| # | Experiment | Status |
| - | ---------- | ------ |
| 20 | [harness](experiments/20-harness/README.md): composed programs against one call per operation; a composed program reads a fifth of the input tokens, less as results grow, and part of the knowledge can be worse than none | done |
| 21 | [bootstrap](experiments/21-bootstrap/README.md): a navigation index and practice tasks from the corpus; the records' index halves what searches list and changes no answer, but the tokens barely move, and an index read off the keywords undoes learned scope | done |
| 22 | [single learner](experiments/22-learner/README.md): solve, diagnose, edit, validate; stricter validation removes regressions at up to 3.4 times the tokens, held-out success barely moves, and the strictest stalls on a latent error | done |
| 23 | [split learners](experiments/23-multi/README.md): split learners and learner trees against one, learning waste, reflection; faster early, no better at the end, duplicates and regressions grow with the leaves | done |
| 24 | [merge](experiments/24-merge/README.md): split learners' revisions merged by union or behind a regression suite; child by child pays with many small leaves, every check loses with two large ones; the page runs Recursa's learners one seed at a time | done, [live](https://softwarewrighter.github.io/X_eTaL-RSI/24-merge/) |
| 25 | [context limit](experiments/25-context/README.md): split learners when one learner cannot hold every failure; with no limit one learner is best, under any limit splitting pays, and the tighter the limit the more leaves it takes | done |
| 26 | [learning to learn](experiments/26-learning/README.md): what a learner remembers of its rejected edits; the harm of remembering for good is all in edits whose task did not improve, forgetting once an edit is kept answers as much for fewer tokens, and memory saves tokens, not tasks | done |
| 27 | [knowledge compilation](experiments/27-compile/README.md): the solver's recurring procedure compiled into a tool; it saves only the composed program (about 5% when loaded on call, 19% more in every prompt), general tools transfer and specific ones do not, tools left behind by learning go stale and a review catches most | done |
| 28 | [X_eTaL coding](experiments/28-xetal-coding/README.md): a real small model (Qwen3-1.7B, recorded and replayed) writes X_eTaL with the compiler, type checker and tests as feedback; its own lessons are generic and partly wrong (held-out passes stay at 4 of 12), the compiler refuses every lesson it writes as checked examples (its corrected example is often its mistake unchanged), and rules compiled from the errors met cut syntax errors from 15 to 1 and raise passes to 6 | done |
| 40 | [four-way](experiments/40-four-way/README.md): fixed, Exo, Recursa and both on one stream of work; answers add up exactly, tokens more than add up, and stale tools conflict with learning | done |
| 41 | [hybrid](experiments/41-hybrid/README.md): each improving the other's learning; tools per concept serve 83% of the work, not 73%, for 6% fewer tokens; the work's record choosing what is learned first does not pay | done |

What the experiments show, hypothesis by hypothesis and with their
negative results, is in [docs/report.md](docs/report.md). The full
list, the hypotheses and the roadmap are in [docs/plan.md](docs/plan.md).

## Related work

[docs/related.md](docs/related.md) sets this beside earlier ways of
improving agents without retraining: in-context learning, in-context
reinforcement learning, XSkill, Recursive Language Models, the Ralph
loop, agentrail-rs, all-together-now, and a continuous-learning
architecture, by what each changes, where it is kept, who checks it and
whether the improver itself improves.

## Libraries

| Library | What | Status |
| ------- | ---- | ------ |
| [Econ](libs/Econ/docs/README.md) | the economics of specialization: break-even, ski rental, budgets | done |
| [Journal](libs/Journal/docs/README.md) | the event history as columns; repeated sequences and their cost | done |
| [Workshop](libs/Workshop/docs/README.md) | a deterministic resource and manufacturing world (gather, carry, make, deliver) | done |
| [Policy](libs/Policy/docs/README.md) | policies as op-code tables run by a fixed interpreter: episodes, tools, calls | done |
| [Guardian](libs/Guardian/docs/README.md) | layered acceptance checks, versions and rollback | done |
| [Evolve](libs/Evolve/docs/README.md) | the improvement loop: an optimizer vector that learns, reviews and swaps tools as work goes on | done |
| [Memory](libs/Memory/docs/README.md) | the optimizer's record of its attempts by problem (self-improving memory, SIM) | done |
| [Corpus](libs/Corpus/docs/README.md) | a fictional firm's documents, tasks and practice tasks with exact answers (Recursa's domain): versions, synonyms, scope | done |
| [Knowledge](libs/Knowledge/docs/README.md) | a knowledge repository as columns (terms, rules, navigation indexes, with source, version, status) and the scripted solver that reads it, its costs both ways; compiled tools and their review | done |
| [Learners](libs/Learners/docs/README.md) | the learners over Knowledge: solve, diagnose, edit, validate, round after round; split learners and their merge; reflection into memory; a context limit | done |

## Development

X_eTaL is not part of this repository: `XETAL_COMMIT` and
`XETAL_LIBRARIES_COMMIT` pin the known-good commits, and `just xetal`
clones X_eTaL and X_eTaL-libraries into `work/` (gitignored), builds the
CLI and links `bin/xetal`. It needs Rust (cargo), and
[uv](https://docs.astral.sh/uv/) for the scripts. `just eval EXPR`
evaluates an expression with every library on the search path.

Each library is its own directory, `libs/<Name>/` (`src/`, `tests/`
with reg-rs baselines and its exports' types, `docs/`, `demos/`), and
each experiment is `experiments/NN-slug/` (README, programs, `reg/`
baselines). `just new-lib` and `just new-exp` start one from
`templates/`; `just test` checks every baseline, `just run-exp NN` runs
an experiment, and `just bless-lib` or `just bless-exp` accepts new
output after its diff is reviewed.

An experiment with a `web/` app has a live page: `just pages` builds the
site into `pages/` (not tracked) with trunk, `just serve` serves it
locally, and `just publish` makes it the `gh-pages` branch that GitHub
Pages serves (each page is checked in headless Chrome first). The pages
share `shared/microscope`, which runs the pinned X_eTaL in the browser.

`just` lists the tasks; `just check` is the fast check before each
commit, and `just push` pushes and then runs the full gate, `just gate`
(the slow experiments too). Work is
planned as agentrail sagas (`agentrail status`); the decisions are in
[docs/plan.md](docs/plan.md), and what this repository needs from
X_eTaL is in [docs/xetal-asks.md](docs/xetal-asks.md). Changes are
listed in [CHANGES.md](CHANGES.md).

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
