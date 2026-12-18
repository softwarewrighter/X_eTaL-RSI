# X_eTaL-RSI -- Implementation Plan

Recursive self-improvement (RSI) in X_eTaL (the eXperimental
Extensible Typed Array Language, developed in `../X_eTaL`): small,
deterministic, measurable experiments in which a system improves the
harness it runs in, and then the procedure by which it improves that
harness, without changing a model's weights. The repository is a
laboratory for papers on that question: Exo (below; Sagas 1 to 4),
SIM (Saga 5) and Recursa (Saga 6). `docs/papers/` has a page for each,
what belongs here, and how experiments are numbered by paper.

| Repo | Answers |
| ---- | ------- |
| X_eTaL | what the language is |
| X_eTaL-ML | why array languages fit machine learning |
| X_eTaL-libraries | language-level extensibility (`.xtl`, `.xtlm`) |
| X_eTaL-extensions | system-level extensibility (native code) |
| **X_eTaL-RSI** | **whether an array language makes self-improvement cheaper, clearer and easier to verify** |

Source: `docs/research.pdf` (an analysis of the Exo paper with
proposed experiments) and `docs/research2.pdf` (the same for Recursa,
with the case for keeping both papers in this repository), both
archival, not normative. This plan turns it
into sagas and steps; `docs/related.md` relates it to earlier work on
improving agents (ICL, ICRL, XSkill, RLM, the Ralph loop, agentrail-rs,
all-together-now). Development is driven by agentrail sagas (one
active saga in `.agentrail/`, finished sagas archived to
`.agentrail-archive/`), as in the sibling repos. Every step ends with
the fast check (`just check`; the full gate, `just gate`, after the
push), docs updated (`README.md`, `CHANGES.md`, this
plan, `docs/xetal-asks.md`, the library's or experiment's README), a
sane `.gitignore`, a detailed commit to `main` (with the `.agentrail/`
changes), `agentrail complete`, and a push.

## The paper: Exo

"Exo: An Architecture for Self-Improving Systems at Runtime"
(Krentsel, Ratnasamy, Stoica, Casado, Goyal; arXiv 2611.00463,
2026-10-30). A frozen LLM drives an agent harness (the *executor*);
the harness's own code, prompts, memory and tools are data the agent
may rewrite, and so is the policy that decides what to rewrite. A
protected *mechanism* layer the agent cannot edit holds an independent
*guardian* that authorizes replacing the executor, an append-only
history, versioned artifacts, the sandbox and credentials, and the
authority to roll back. The separation is the exokernel's: policy is
evolvable, mechanism is fixed.

Two ideas make the loop collapse into the system: *optimizer
symmetry* (ordinary work and policy revisions use the same action
interface) and *operational homoiconicity* (the harness's
implementation is manipulable data).

Reported results are mostly efficiency, not capability: AppWorld cost
per held-out task 0.359 to 0.141 dollars at unchanged 96.9% success;
SREGym diagnosis 81 to 53 seconds; coding cost per issue 0.507 to
0.436 at 100% resolved; in a RuneScape-like world, transfer runs cost
about a quarter of Codex's. Improvement is an investment that pays
only when reused, a smaller model benefited little (a capability
threshold), and the default guardian checks only that the replacement
builds.

### Three levels (a teaching frame, not the paper's)

1. Learn from experience: memory, retrieval, reflection.
2. Improve how work is done: tools, workflows, context policies.
3. Improve how improvement is done: the proposer, the evaluator and
   the schedule of reflection themselves.

## Guiding principle

Every claim is an experiment with a control. An experiment here is a
small X_eTaL program over a deterministic, simulated workload whose
cost is counted (model calls and tokens as units, never dollars), run
by every ablation group, with the result pinned by a reg-rs baseline.
Simulations are labeled as simulations: they show the mechanics of
RSI, they are not evidence that a model learns.

## Architecture decisions

- **A1** Policy is data, mechanism is code. X_eTaL deliberately has no
  run-time `execute` (its lang-choices B29: static types). So an
  evolvable policy is an *array program over a fixed, typed set of
  primitives* (op codes, parameter vectors, tables), interpreted by
  library code the policy cannot change; rewriting the policy is
  array manipulation, and the interpreter, the cost meter and the
  guardian are the protected mechanism. This is the research's
  "constrained policy representation" (its Strategy C) and gives
  operational homoiconicity without `execute`.
- **A2** Textual self-modification (a model writing new X_eTaL) goes
  through the mechanism outside the program: a host harness writes the
  candidate `.xtl`, and the guardian runs `xetal type`, the candidate's
  tests and held-out tasks with the pinned CLI. No step depends on it
  until the deterministic experiments are done (Saga 3).
- **A3** Deterministic first: every experiment runs with no model and
  no network, from fixed seeds (`--seed 1`), so its output is a
  baseline. A model ("oracle") is a cost-charging stand-in whose
  answers are scripted or computed; a real local LLM comes later
  behind the same interface.
- **A4** Cost is counted, not estimated: the interpreter charges each
  primitive executed, each oracle consultation (a "model call") and
  each improvement attempt, into an append-only journal (an array of
  events). Every metric (cumulative cost, break-even, accepted and
  rejected revisions) is an array expression over the journal.
- **A5** Ablation groups as in the research: A baseline (no memory),
  B memory, C tool learning, D self-improving harness, E recursive
  (the optimizer editable too). Each experiment runs the groups it can
  distinguish, on training and held-out tasks, and reports negative
  results too.
- **A6** Layout follows the siblings: `libs/<Name>/` as in
  X_eTaL-libraries (src, tests with reg-rs baselines and `types.rgt`,
  docs, demos), and `experiments/<NN-slug>/` (README.md, programs,
  reg/ baselines), one sub-project each, never reaching into another.
- **A7** X_eTaL is not tracked here: `XETAL_COMMIT` and
  `XETAL_LIBRARIES_COMMIT` pin known-good commits cloned into the
  gitignored `work/` (as X_eTaL-ML does). General libraries come from
  X_eTaL-libraries (Check for tests); RSI-specific ones live here;
  anything general we write is offered upstream.
- **A8** The guardian is layered (the research's proposal, beyond
  Exo): well-formed and typed, capability check (only allowed op
  codes), unit tests, held-out regression, resource budget, then
  shadow execution against the incumbent; a rejection keeps the old
  policy and records why. Its criteria are outside the policy's
  reach.

## Layout

```
libs/<Name>/            src/ tests/ docs/ demos/ README.md
experiments/NN-slug/    README.md, NN-slug.xtl, reg/ baselines
templates/              starting points for a library and an experiment
scripts/                the tooling (just calls these)
docs/                   plan.md, xetal-asks.md, research.pdf, research2.pdf, report.md, related.md
docs/papers/            a page for each paper studied, and the policy for adding one
work/                   gitignored: the X_eTaL clones, scratch
```

## The libraries (planned)

| Library | Alias | What |
| ------- | ----- | ---- |
| Econ | `ec:` | the economics of specialization: fixed versus improving cost, break-even, a bounded improvement budget |
| Journal | `jr:` | the append-only event history as columns; frequency of action sequences (n-grams), cost by sequence |
| Workshop | `ws:` | the deterministic task world: gather, carry, make, deliver (the research's resource and manufacturing world), with an op-code action set and its cost meter |
| Policy | `po:` | policies as op-code programs: interpret, compose, define a tool (macro op), diff two versions |
| Guardian | `gd:` | the layered acceptance checks, version history and rollback |
| Evolve | `ev:` | the improvement loop: an optimizer vector interpreted by fixed code that learns, reviews and swaps tools |
| Memory | `mm:` | the optimizer's record of its attempts by problem (self-improving memory) |
| Corpus | `co:` | a deterministic domain of documents: a fictional firm's matters, documents, versions and terms, with tasks whose answers are computed from it |
| Knowledge | `kn:` | a knowledge repository as columns: entries (term mappings, inclusion rules, an index) with source, version and status |
| Learners | `le:` | solve, diagnose, edit, validate; split, merge, reflect: the learning procedures as fixed code over Knowledge |

## The experiments (from the research, renumbered as built)

| # | Experiment | Shows | Complexity |
| - | ---------- | ----- | ---------- |
| 01 | tool synthesis | repeated action sequences found in the journal and made into tools; model calls fall | low |
| 02 | context optimization | context filtered and compressed by a learned policy; prompt size against retention | low |
| 03 | policy evolution | accepted and rejected revisions with their measurements | medium |
| 04 | recursive optimizer | group D against group E: does editing the optimizer pay? | high |
| 05 | specialization cost | when improvement pays and when it does not; a bounded budget | low |
| 06 | transfer | a harness evolved on one task family, run on unseen ones | medium |
| 07 | guardian | defective revisions rejected or rolled back, history intact | medium |
| 08 | incident diagnosis | runbooks learned in a simulated service graph | high |
| 09 | coding harness | checks and context learned from compiler and test failures | high |
| 10 | small models | a capability threshold, with constrained policies | high |
| 11 | self-improving memory | the optimizer keeps a record of its attempts by problem (SIM); carried across a change of work or of world | medium |
| 20 | harness (Recursa) | composed programs against one call per operation: tokens entering the context | low |
| 21 | bootstrap (Recursa) | a navigation index learned from the corpus: search cost and accuracy | medium |
| 22 | single learner (Recursa) | solve, diagnose, edit, validate: held-out success and the price of validation | medium |
| 23 | multi-learner (Recursa) | split learners against one; how to split; merge conflicts, stalls and rework | high |
| 40 | four-way (comparison) | fixed, Exo, Recursa and both on one workload: additive, redundant or in conflict | high |

Numbers by paper (`docs/papers/README.md`): 01 to 19 the harness
papers (Exo, SIM), 20 to 29 Recursa, 40 to 49 comparisons and hybrids.

Hypotheses (from the research): H1 harness evolution cuts cost
without cutting correctness; H2 learned policies transfer; H3 editable
optimizers beat fixed ones; H4 compact X_eTaL policies take fewer
tokens to inspect and change; H5 types and purity cut defective
revisions; H6 stronger guardians pay for their cost; H7
specialization partly makes up for a weaker model; H8 structured
policies lower the capability needed to self-improve.

## Saga 1 -- foundation  [DONE 2026-11-24]

1. scaffold [DONE]: agentrail, CLAUDE.md/AGENTS.md, README, CHANGES, license
   files, this plan, the asks file, `.gitignore`, justfile, the gate.
2. xetal-pin [DONE]: the pinned X_eTaL and X_eTaL-libraries (clones in
   `work/`), `scripts/xt`, `just eval`, the X_eTaL check and the asks
   check in the gate.
3. layout [DONE]: `libs/` and `experiments/` with templates, runners (reg-rs),
   `just new-lib`, `just new-experiment`, `just test`.
4. econ [DONE]: the Econ library and experiment 05 (specialization cost):
   break-even over workloads of varying repetition, and a bounded
   budget allocated by expected reuse.
5. related [DONE]: docs/related.md (the user): this repository beside
   ICL, ICRL, XSkill, RLM, the Ralph loop, agentrail-rs,
   all-together-now and the continuous-learning architecture of the
   author's blog.
6. pages [DONE]: the first live page, on GitHub Pages (pulled forward at the
   user's request): X_eTaL-ML's page shell and publishing, and
   experiment 05 as the break-even simulator, computed in X_eTaL in the
   browser.
7. journal [DONE]: the Journal library: events as columns, n-gram counts of
   action sequences, cost per sequence, the top candidates for a tool.
8. workshop [DONE]: the Workshop world and the Policy interpreter: op codes,
   a fixed-harness baseline (group A) that consults the oracle for
   every action.
9. explain-05 [DONE]: experiment 05's page and README explain where its
   rules come from (the user asked), with references.
10. tool-synthesis [DONE]: experiment 01: groups A, B, C on the Workshop,
   tools synthesized from the journal's n-grams, model calls and
   correctness compared, held-out tasks.
11. guardian [DONE]: the Guardian library and experiment 07: layered checks,
   deliberately defective candidates, rollback with history intact.

12. page-01 [DONE]: the second live page (the user asked when): experiment 01
    in the browser.

## Saga 2 -- recursion  [DONE 2026-11-27]

Experiments 03 (policy evolution), 04 (recursive optimizer: groups D
and E, the optimizer's own parameters as an editable policy), 06
(transfer to unseen and unrelated task families), and 02 (context
optimization), with a written report of the results, negative ones
included.

1. evolve [DONE]: the Evolve library (`ev:`), the improvement loop as
   protected mechanism: an optimizer is a parameter vector (shortest
   and longest tool, tools kept, the journal window learned from, how
   often to revise), interpreted by fixed code that synthesizes
   candidates from the recent journal, reviews them with the Guardian
   and runs the work with whatever is accepted. Experiment 03 (policy
   evolution): A fixed, C tools learned once, D evolving (guarded and
   unguarded) on a stream of batches whose recipe shifts; the timeline
   of accepted and rejected revisions and what each cost.
2. recursive [DONE]: experiment 04 (the paper's central question, H3): group
   E edits its own optimizer vector (a fixed meta-level replays recent
   work under neighboring optimizers and adopts a better one through
   the guardian) against D with fixed optimizers, well and badly
   tuned; what the meta-level costs and when it pays.
3. page-04 [DONE]: the third live page: experiments 03 and 04 in the browser
   (the policy timeline, D against E).
4. transfer [DONE]: experiment 06: a harness evolved on one family run on
   near (new recipes) and unrelated (wood-only, ore-only) families,
   with and without continued evolution (H2).
5. context [DONE]: experiment 02: which tools stay in the prompt (retiring
   unused ones by a learned rule), prompt size against calls saved.
6. report [DONE]: `docs/report.md`: what the experiments show, hypothesis by
   hypothesis, negative results and limits included.

## Saga 3 -- models  [DONE 2026-12-08]

Real local models propose the tools, recorded once and replayed
(A3): a host harness (Rust, in this repository) asks a model served by
llama.cpp for a tool from the Workshop's recent work, records the
prompt, the answer, its tokens and the model's settings, and parses the
answer into op codes; experiment 10 replays the recorded proposals
through Evolve's loop and the Guardian, deterministically, beside the
scripted synthesizer, the fixed harness and the cold start. Models
(the user's choice): ByteDance's Ouro (1.4B and 2.6B Thinking, looped:
its layers run 4 times per token, a count set at load time, so the
loop count is a compute dial), served by a llama.cpp built from the
unmerged Ouro support (ggml-org/llama.cpp PR 29823), and a stock
Qwen3-1.7B as the control. The native parts of a live (not replayed)
harness belong in `../X_eTaL-extensions`.

1. record [DONE]: Evolve's `r_eplay` (a table of proposed tools, a row
   per batch, reviewed in place of the synthesizer's); experiment 10's
   prompts (`traces.xtl`: the window of each revision, the same for
   every arm because tools never change the ops); the recording
   harness `tools/propose` (Rust: prompt, llama-server at temperature
   0 and seed 1, the answer's `TOOL:` line parsed into op codes, the
   whole exchange kept as JSON lines) and `scripts/record-models.sh`;
   recordings of Ouro-1.4B at 1, 2 and 4 loops, Ouro-2.6B at 2 and 4,
   and Qwen3-1.7B in `experiments/10-small-models/rec/` (llama.cpp branch
   pr-29823-ouro at 3b6e334e4, Q8_0, an M1 Max; about 75 minutes).
2. small-models [DONE]: experiment 10: the recordings replayed beside the
   fixed harness and the synthesizer, guarded and accepted if they
   build; usable answers, accepted tools, tokens, the model's own
   tokens and time, the loop count as a compute dial; checked claims.
3. page-10 [DONE]: experiment 10's live page: the recording and the
   number of guardian layers chosen, fixed, synth and the model replayed
   in the browser, every answer with its verdict and the end of its
   reply; the sampled recordings (temperature 0.6: Ouro mostly skips
   its reasoning, and its tools get worse) in `sampled.xtl` and on the
   page.
4. report [DONE]: experiment 10 in `docs/report.md` (H1, H5, H6, H7
   and H8: a threshold that moves with compute a token; H4 and H8's
   structure comparison still need an unstructured arm), the Exo, SIM
   and related-work pages.

## Saga 4 -- explorer  [PROPOSED]

The RSI Explorer page: a fixed and a self-improving agent side by side
in the browser (WASM, the deterministic mode, clearly labeled a
simulation), the policy timeline, each version's code, pause and
replay; published as X_eTaL-ML's pages are. The site's landing page
becomes the laboratory's: a section per paper (Exo, SIM, Recursa),
then the comparisons, each page marked simulation or replay.

## Saga 5 -- memory  [DONE 2026-12-01]

Self-improving memory (SIM; Yu, Xia, Pan et al., Google, "Self-Improvement
Memory Enables Continual Recursive Self-Improvement",
[arXiv 2611.18856](https://arxiv.org/abs/2611.18856)): the harness
optimizer, not the policy, keeps an append-only record of its edits
grouped by the problem each addressed, with the prediction written
before evaluation and the outcome after; the record is carried when the
benchmark or the model changes (continual RSI). They report a 2.36
point gain over continuing without it (9 of 10 paired coding runs),
with no pruning, the whole record read every round, and the
optimizer's own search fixed. Deterministic here, as data (A1):

1. memory [DONE]: a Memory library (`mm:`): the record as columns, a row per
   attempt: problem (a deterministic diagnosis from the journal: the
   costliest repeated op sequence the running tools do not cover, as
   one number), round, candidate key (`ev:k_eys`), context (recipe and
   costs), predicted calls saved (written before review), observed
   saved, verdict; problems merged on equal keys; nothing deleted.
   Evolve reads it through a seventh optimizer number, the memory mode:
   none, problems only, full.
2. sim [DONE]: experiment 11: the paper's arms on the Workshop: cold start
   (no harness, no memory), harness transfer (the tools, no memory),
   problems only, full SIM, across a change of work (06's families,
   recipes that come back as in 02) and a change of world (the price
   of a call or of a schema, 02's two prices). What memory can save
   here: a candidate that failed review for the same problem in the
   same context is not proposed again (experiment 03's D had three
   revisions in a row rejected at layer 5, each reviewed in full, and
   reviews are the dominant cost);
   a tool accepted for a problem that comes back is proposed again
   instead of relearned (02); predictions that keep missing discount a
   proposal. Charged: reading the whole record every round, by entry,
   so its growth has a price; a capped-record ablation; and the
   paper's own negative, retained harm, tested by a reader that
   ignores the context column.
3. page-11 [DONE]: the fourth live page: the record growing batch by batch,
   each entry lit when it decides a proposal, the arms' totals.
4. report [DONE]: the results added to `docs/report.md`.

A model-written variant (the proposer names the problem in words and
decides which entry a diagnosis matches, as in the paper) belongs to
Saga 3's host harness.

## Saga 6 -- recursa  [DONE 2026-12-11]

Recursa (Zhu, Lin, Shi, Lin, Zhou, Alibaba, "Recursa: Toward
Recursively Self-Improving Foundation Model Systems",
[arXiv 2611.04035](https://arxiv.org/abs/2611.04035)): a knowledge
repository (instructions, skills, memory) bootstrapped from a domain's
materials and refined by recursive learners that split, merge and
reflect; held-out all-pass 30% to 55% (DeepSeek-V4.1-Flash) and 35% to
46% (Qwen3.8-Flash) on Harvey LAB, a single learner well below split
learners. `docs/papers/recursa.md` has the summary and the mapping.
Deterministic first, as data (A1); no existing path moves. The
analysis in `docs/research2.pdf` adds the deeper learner tree, merging
as its own experiment and the learning metrics below; its executable
skills, learning how to learn and the X_eTaL-coding domain are Saga 7.

1. corpus [DONE]: a Corpus library (`co:`): a fictional firm as columns (matters,
   practice groups, documents with type, date, version and the
   version each supersedes, concepts under several terms) and tasks
   with exact answer sets computed from it, split 60/20/20 into
   training, validation and held-out tasks (held-out tasks never seen
   by a learner). 120 documents (24 revisions), 60 tasks; the traps
   cost a reading that falls into all three 53 tasks of 60 (8 of 12
   held-out), each alone 32 to 44.
2. solver [DONE]: a Knowledge library (entries as columns with source,
   version and status) and a scripted solver whose search and
   inclusion depend on it, its turns and the tokens entering its
   context counted; experiment 20, one call per operation against a
   composed program. Composed reads a fifth of the input tokens (a
   fifteenth at 300 tokens a listed document) in 2 turns a task; the
   synonyms alone answer fewer held-out tasks than nothing.
3. bootstrap [DONE]: a navigation index and practice tasks from the
   corpus (Knowledge's `r_egistry` and `s_urface`, Corpus's
   `p_ractice`); experiment 21. The records' index halves what
   searches list with all entries and changes no answer (the paper),
   but the tokens barely move (the read is a turn); an index read off
   the keywords lists more than none and, once scope is learned, costs
   23 of 60 tasks; practice tasks asking what a held-out task asks are
   dropped (7 of 40).
4. learner: a Learners library: the leaf loop (solve, diagnose from
   the trace, edit, validate on the failed tasks and a sample of the
   passed, keep only edits without regressions), a diagnosis budget a
   round; experiment 22, training against held-out, with the learning
   metrics every later experiment reports: all-pass rate a round, gain
   over the start, regression rate (tasks that passed and now fail),
   gain per token spent, and the repository's size against its gain.
   [DONE]: Learners (`le:`): edits as entry matrices (add or retire),
   a diagnosis from the reference (retire, join terms, rule 1, rule 2;
   one in four wrong by rule, a seed choosing which), rounds with five
   ways of deciding on an edit. Experiment 22 (8 seeds, since step 5):
   perfect diagnoses learn every task in 5 rounds; with wrong ones,
   stricter validation cuts regressions (65 to 0) at up to 3.4 times
   the tokens, but held-out success is within noise for every way (82
   to 87 of 96); the strictest stalls on a latent wrong label that
   makes correct edits break passed tasks.
5. multi: split learners (by topic, failure, skill and at random) and
   a tree of them (depth 1 to 3, branching 2 or 3), reflection into
   memory; experiment 23, single against split learners at equal
   tokens and at equal rounds (wall clock); stalls and rework counted.
   [DONE]: Learners' `l_eaves`, `m_erge` (union, duplicates and
   conflicts counted), `t_ree` (epochs of leaves side by side), and
   reflection (a rejected edit kept as a kind-5 memory entry, never
   proposed again). Experiment 23, 8 seeds: no split beats one learner
   on held-out tasks at equal rounds or tokens (the paper's gain is
   not reproduced: a scripted learner has no context limit); leaves
   are 9 times faster in the first 2 rounds; duplicates grow with the
   leaves (37 to 321), unchecked merges regress and conflict, 27
   leaves stall most; reflection that never forgets costs a single
   learner 32 training and 9 held-out tasks.
6. merge: merging children's revisions as its own step: duplicates
   removed, conflicts detected, the merged repository checked against
   a regression suite before it is accepted (else the parent's kept),
   every entry carrying its parent version, source tasks and
   validation; experiment 24, what each merge rule keeps and loses.
   [DONE]: `t_ree`'s merge rules (union; the whole merge checked
   against the regression suite, the training tasks answered at the
   epoch's start; child by child; child by child with the validation
   tasks), merged entries carrying source task and version (epoch).
   Experiment 24, 2 leaves by topic and 8 at random, 8 seeds: no
   checked merge regresses; checking the whole merge is worst with
   either tree; with 8 leaves child by child beats union (87 against
   84 held-out of 96) at 2.9 times the tokens; with 2 leaves every
   check loses to union (a refused leaf is half the epoch's learning,
   and the same leaf is refused again).
7. page and report [DONE]: experiment 24's live page, Recursa's
   learners in the browser (one seed: leaves, split, merge, validation,
   wrong diagnoses, reflection; the repository with provenance, wrong
   joins lit), tested natively against experiment 24; the Recursa
   section of `docs/report.md`; the Recursa page's results.

## Saga 7 -- compile  [PLANNED]

Beyond the paper, from `docs/research2.pdf`, and what Saga 6 left
open: split learners did not pay without a context limit (23), a
memory that never forgets locked out correct edits (23), a check that
only forbids regressions protected a latent error (22, 24), and the
gate grew slow (experiments 23 and 24 take about 3.5 minutes). Steps:

0. budget [DONE]: the gate in two speeds (the user, 2026-12-11):
   `just check` before each commit (the experiments over 30 seconds
   skipped, the pages' tests in release: about 2 minutes), `just push`
   then the full gate, failures fixed forward. A context limit in
   Learners (the configuration's eighth field: a diagnosis reads every
   failed task; more than n overloads a learner, its diagnoses wrong
   more often), and experiment 25: with no limit one learner is best
   (23 again); under limits 24, 12 and 6 splitting pays at equal
   rounds and tokens, and the tighter the limit the more leaves it
   takes (at 6, held-out 79, 81, 83, 87% for 1, 2, 4, 8 leaves).

1. learning to learn [DONE]: a memory entry records why its edit was
   refused (its task did not improve, or it broke a passed task), and
   Learners' reflect field chooses what is remembered (nothing, every
   rejection, broke only, did not improve only, until an edit is kept).
   Experiment 26: the harm of remembering for good is all in edits
   whose task did not improve; forgetting once an edit is kept answers
   exactly what no memory answers for 5% fewer tokens; memory saves
   tokens, not tasks. Not tried: remembering which splits paid or which
   kept edits regressed (open).
2. knowledge compilation [DONE]: Knowledge compiles the solver's
   procedure for a recurring term into a tool (general or specific),
   runs work with tools listed in every prompt or loaded when called,
   and reviews tools with a shadow layer. Experiment 27: a tool saves
   only the composed program (about 5%, loaded when called; 19% more in
   every prompt); the review pays back after about 1300 tasks; specific
   tools do not transfer (44% against 86% unreviewed; review rejects
   72 of 80); tools left as learning goes on go stale (58%), and a
   second review brings back 83%.
3. four-way [DONE]: Knowledge's w_ork prices a task without a tool in
   either mode. Experiment 40, a stream of 10 batches of 20 practice
   tasks: answers add up exactly (Exo changes none, Recursa takes 10%
   to 73%); tokens more than add up (tools save a learned repository
   2.3 million tokens, an empty one 0.75); tools kept as learning goes
   on conflict with it (59% against 73%); reviewing every tool every
   batch costs more than the tools save.
3a. hybrid [DONE]: Knowledge's c_oncepts (a tool per concept the
   repository names, serving every synonym it has learned) and a_sked
   (the harness's record of what the work asks, kind 6 entries); a
   learner with a record diagnoses the work's most asked failures first
   (each term's first failure before any second). Experiment 41,
   against experiment 40's both: concept tools serve 83% of the work
   against 73%, for 6% fewer tokens and the same answers; the record
   answers 5 more tasks of 800 while learning goes on but costs 10%
   more learning and 2 held-out tasks: no gain at equal tokens (the
   work and the training come from one generator). The hybrid answers
   what the record answers for 1% fewer tokens than both. Not tried:
   tools making validation cheaper (a tool cannot check an edit to the
   repository it froze).
4. X_eTaL coding [DONE]: the first real domain, a learner writing
   X_eTaL with the compiler, the type checker and tests as feedback,
   recorded and replayed as in Saga 3; experiment 28. tools/coder asks
   Qwen3-1.7B (temperature 0, seed 1) for 24 functions, 12 trained on
   and 12 held out paired by skill, 3 attempts each with the error or
   the failing test as feedback, and a one-line lesson after each
   failed training task; the held-out tasks are asked with no lessons
   and with the 8 learned. The lessons are generic and partly wrong;
   held-out passes stay at 4 of 12 (first attempt 3 to 4), first
   attempts in a training class 8 to 6: no evidence the model stops
   repeating its mistakes. Borrowed syntax (commas between parameters,
   C's ternary) recurs on 27 of 33 held-out retries; 16 of 87 attempts
   spend all 8192 tokens thinking. coder check, in the gate, reruns
   every recorded program. Not tried: lessons compiled from the error
   classes (experiments 27, 40, 41) given to the model.
4a. grounded lessons [DONE] (the user asked how to fix the vague and
   wrong lessons): experiment 28 gains two arms, each its own
   recording. checked: the model writes a lesson as a rule with a
   WRONG and a RIGHT example, kept only if the compiler agrees (WRONG
   fails with an error the task met, RIGHT runs), one second try. The
   compiler keeps none of 14: 13 RIGHT examples fail, and on 5 of 7
   tasks RIGHT is WRONG unchanged (the model cannot say what its
   mistake was); held out with no lessons, its first attempts are the
   none arm's exactly. compiled: no model lesson; rules.txt, a rule
   with checked examples for each error kind met in training (coder
   rules, in the gate). Syntax errors fall from 15 to 1, held-out
   passes within 3 attempts from 4 to 6, retries repeating their class
   from 15 of 17 to 4 of 15, for 45% longer prompts; the failures left
   are wrong answers and no program. The feedback no longer names the
   temporary directory. Open: a model writing such rules from the
   record, checked.
5. page and report.

## Open questions

- Q1 The cost units: model calls and a token proxy per call; whether
  to weigh oracle calls by context size (experiment 02 needs it).
- Q2 Whether the Workshop should be shared with X_eTaL-games (a game
  world the user may already have) or stay a minimal world here.
- Q3 Saga 3's model host: decided 2026-12-02: llama.cpp with Ouro
  (patched) and a stock Qwen3-1.7B control on the M1 Max; the recording
  harness lives here, a live one's native parts in X_eTaL-extensions.
- Q4 Saga 6's domain: a generated fictional firm first (exact answers,
  no knowledge the model already has); X_eTaL coding is Saga 7's
  (the analysis's priority), COR24 or a fictional instruction set
  later.
