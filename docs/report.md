# Report: experiments 01 to 07, 10, 11 and 20 to 24

What the deterministic experiments in this repository show about
self-improving harnesses, hypothesis by hypothesis, negative results
included. Each experiment's README has its method, numbers and limits;
this page draws them together. The architecture studied is Exo
(Krentsel, Ratnasamy, Stoica, Casado, Goyal; "Exo: An Architecture
for Self-Improving Systems at Runtime",
[arXiv 2611.00463](https://arxiv.org/abs/2611.00463)); the hypotheses
are the research's, listed in [plan.md](plan.md). Experiments 20 to 24
follow a third paper, Recursa, whose questions are its own; they have
a section of their own below.

## What was run

Every experiment is a small X_eTaL program over a deterministic world,
the Workshop: gather wood and ore, make devices, deliver them, nine op
codes. The "model" is a scripted expert that is always right and is
charged for every call (500 tokens). A harness is data: a table of
tools, each a sequence of op codes, run by a fixed interpreter (plan
A1; X_eTaL has no run-time `execute`). What changes the harness is data
too: an optimizer vector read by fixed library code (Evolve), and every
change is reviewed by a layered guardian (Guardian) before it runs.
Costs are counted in tokens: production (the work), writing tools,
reviews, in experiment 04 a meta-level's reads, and in experiment 11
reading the optimizer's record of its attempts. Experiment 11 follows
a second paper, SIM (Yu, Xia, Pan et al., "Self-Improvement Memory
Enables Continual Recursive Self-Improvement",
[arXiv 2611.18856](https://arxiv.org/abs/2611.18856)).

These are simulations. They show the mechanics and the economics of
self-improvement in a world where they can be measured exactly. In all
but one, a scripted synthesizer proposes the changes, so they are not
evidence that a model would propose or benefit from them. Experiment
10 is the exception: real local models (Ouro-1.4B and -2.6B, a looped
model run at 1 to 4 loops, and a stock Qwen3-1.7B) proposed the tools,
once each, recorded and replayed through the same loop and Guardian.
The world, the expert doing the work and the prices stay simulated.

| # | Experiment | Its finding in one line |
| - | ---------- | ----------------------- |
| 01 | [tool synthesis](../experiments/01-tool-synthesis/README.md) | tools learned from history cut calls by more than half on similar work; the same lesson as a hint costs 21% more; long tools stop fitting when work shifts |
| 02 | [context optimization](../experiments/02-context-optimization/README.md) | which tools to keep in the prompt depends on the price of context; retiring idle tools churns |
| 03 | [policy evolution](../experiments/03-policy-evolution/README.md) | evolving halves production, but reviewing every revision costs more than it saves at this scale |
| 04 | [recursive optimizer](../experiments/04-recursive-optimizer/README.md) | tuning the optimizer matters more than evolving; editing it rescues a bad one, not a good one |
| 05 | [specialization cost](../experiments/05-specialization-cost/README.md) | improvement pays only past a break-even in reuse; a rent-or-buy rule bounds the loss |
| 06 | [transfer](../experiments/06-transfer/README.md) | general tools transfer to near work, specific ones nowhere, nothing to far work |
| 07 | [guardian](../experiments/07-guardian/README.md) | layered checks stop each defect at its own layer; "it builds" lets them through |
| 10 | [small models](../experiments/10-small-models/README.md) | small local models can propose tools that save, given enough compute a token; the fluent control proposes worse ones; counting still beats every model |
| 11 | [self-improving memory](../experiments/11-self-improving-memory/README.md) | a record of attempts by problem pays on recurring work, mostly in reviews not rerun; an entry's context cuts both ways |
| 20 | [harness](../experiments/20-harness/README.md) | a composed program reads a fifth of the input tokens of one call per operation; part of the knowledge can be worse than none |
| 21 | [bootstrap](../experiments/21-bootstrap/README.md) | a navigation index halves what searches list and changes no answer, but the tokens barely move; an index read off the surface undoes learned scope |
| 22 | [single learner](../experiments/22-learner/README.md) | stricter validation removes regressions at up to 3.4 times the tokens; held-out success barely moves; the strictest stalls on a latent error |
| 23 | [split learners](../experiments/23-multi/README.md) | leaves learn faster early but end no better than one learner; duplicates grow with the leaves; reflection that never forgets hurts |
| 24 | [merge](../experiments/24-merge/README.md) | checked merges never regress; checking the whole merge is worst; child by child pays with many small leaves, loses with two large ones |

## Hypotheses

### H1 Harness evolution cuts cost without cutting correctness

**Holds for production; once verification is paid, at this scale,
only for an optimizer that remembers what it tried.** Learned tools cut model calls by more than half on work like
their history (01: 98 to 44 calls) and never changed what was done:
every group of every experiment finished every task, with the same
ops. A harness that keeps revising halves production tokens on a
shifting stream (03: 165480 against 336000). But a guarded revision
before every batch costs more in reviews than it saves (03: 318360
review tokens; 509340 in all against 336000), and only some optimizer
settings come out ahead of never evolving (04: the best of 180 saves
32%; experiment 03's settings spend 44% more). Improvement is an
investment that pays only when reused (05: always improving costs 3.45
times the fixed harness on work that never recurs). An optimizer that
remembers what it tried is one way to reuse it: on a target whose
recipes partly recur, only the arms with a record of their attempts
spent less than never revising (11: 447400 against 468000; starting
cold 534360). With real models proposing the tools (10), accepted if
they build, every model with a usable answer beat the fixed harness
(203280 to 307560 against 336000), and every task was still done; the
best, Ouro-2.6B at 4 loops, came within 13% of the synthesizer's
production (197280 against 173880). Guarded, none did, as in 03.

### H2 Learned policies transfer

**Holds for general tools on near work only, and for the optimizer's
record of its attempts where the work recurs.** A tool that is a whole
procedure saves 72% on the work it was learned from and is dead weight
everywhere else (06: 4% more than no tools); short, general tools save
less at home (21%) but still 13% to 17% on near families, within 5% of
a harness that keeps evolving there. Nothing transferred to a family
with a different route, and a learned harness was never a better start
than none off its own recipe. Experiment 01 found the same split on
held-out tasks. What did transfer to new work was the optimizer's
record of what it had tried (11): carrying the harness alone saved
nothing against a cold start, while carrying the record as well saved
16%, as SIM found with models. Across worlds the record transfers only
as far as its entries' verdicts do not depend on the world: routes
learned where schemas cost 20 tokens served where they cost 200, but
only to an optimizer blind to the context; rejections judged where
they cost 2000 misled one at 20 (the paper's retained harm).

### H3 Editable optimizers beat fixed ones

**Holds only against a badly tuned fixed optimizer.** A meta-level
that replays recent work under neighboring optimizer settings and
adopts the cheapest halved the cost of a badly tuned optimizer and cut
experiment 03's settings by 21%, for 4% to 6% of its tokens (04). It
never moved from well-tuned settings (pure overhead, 6%), never
reached the fixed harness from a poor start, and its own settings
(how much to replay, how often) mattered as much: fixing them stops
the tower of improvers but does not remove the choice.

### H4 Compact X_eTaL policies take fewer tokens to inspect and change

**Not measured.** The policies here are small integer arrays (a tool
table, a five- or six-number optimizer), and every metric is an array
expression over the journal. In experiment 10 the models read the
work and wrote a tool as action names, not as X_eTaL, and only one
representation was tried, so there is still nothing to compare.

### H5 Types and purity cut defective revisions

**Not measured as a rate.** Policies as data cannot be ill-typed by
construction, and the guardian's first layers stop malformed and
over-capable tables before anything runs (07: an unknown op code at
layer 1, an unsupervised delivery at layer 2). Whether types reduce
how often a model proposes defects needs a model. Experiment 10 had
one, and no proposal that reached the Guardian failed its structural
layers (1 to 3): the fixed vocabulary moved the defects earlier, into
answers the parser could not use (28 of 66 greedy answers: unknown
actions, mostly reasoning cut off at the token limit, a tool weighed
rather than chosen). Every rejection of a well-formed tool was
economic (layers 5 and 6). Without an unstructured arm this is not a
rate either.

### H6 Stronger guardians pay for their cost

**Holds for correctness, not for tokens, at this scale.** The layered
guardian stopped every defective candidate (07), where Exo's default,
"it builds", let through a failed task and three unsupervised
deliveries, and a circuit breaker rolled back only after the damage.
In tokens, reviews cost more than the production they protected (07:
27,000 to 35,000 tokens a candidate; 03: unguarded evolution spent the
fewest tokens). A guardian can also be wrong the other way: judged on
a fixed held-out set it rejected the adaptation to shifted work (07).
The review's cost relative to the work it guards is what decides H6
in tokens; here the work between revisions is small. Real proposals
(10) sharpen it: the guardian kept the stock Qwen3's tools out of
production (253440 guarded, 295560 accepted if they build), but
reviewing its many bad proposals cost 675160 tokens, the most of any
arm; for Ouro-2.6B at 4 loops it accepted the tools "it builds" did,
and production was the same (197280). The guardian's worth grows with
how often the proposer is wrong, and so does its bill.

### H7 Specialization partly makes up for a weaker model; H8 structured policies lower the capability needed to self-improve

**Partly addressed: a threshold shows, and it moves with compute a
token.** In experiment 10 the models improve the harness; the work is
still done by the scripted expert, so H7 as stated (a weak model doing
the work) is not tested. As proposers, given a window of recent work
in a fixed vocabulary of nine actions:

- Ouro-1.4B gave nothing usable at 1 or 2 loops (every answer ran to
  the 4096-token limit) and 7 usable tools in 11 at 4, its trained
  depth. Ouro-2.6B was usable at 2 loops (10 of 11), and at 4 it
  followed the shifting work a batch sooner and saved the most of any
  model, at 2.5 times the time. Exo's capability threshold appears
  here as a property of compute a token as well as of size.
- The stock Qwen3-1.7B answered every time, in the right form, and
  most of its tools made things worse: fluency is not the capability
  that matters.
- Reasoning paid: sampled at temperature 0.6, the Ouro models mostly
  answered without reasoning, in under a third, at most, of the tokens,
  and wherever they had reasoned greedily their sampled tools saved
  less.
- No model beat the synthesizer, which counts the journal's sequences
  (179880 accepted if it builds, against 203280 for the best model).
  Where the best tool is a counted n-gram, counting is cheaper than
  reading.

H8 needs the same models with and without the structure (free-form
code, or no fixed vocabulary); that comparison is not run. One prompt,
one recording a configuration and temperature, and one seed: the
spread is unknown.

## Recursa: experiments 20 to 24

Recursa (Zhu, Lin, Shi, Lin, Zhou; "Recursa: Toward Recursively
Self-Improving Foundation Model Systems",
[arXiv 2611.04035](https://arxiv.org/abs/2611.04035)) improves a
knowledge repository, not a harness: learners solve training tasks,
diagnose failures, edit the repository and validate each edit; split
learners learn side by side and their revisions are merged. It reports
held-out all-pass rising from 30% to 55% on a legal benchmark, and
split learners well above a single one.

Here the domain is a fictional firm (Corpus): 120 documents, concepts
written under several terms, practice groups that a document's keywords
sometimes misname, superseded versions, and 60 tasks with exact
answers (36 training, 12 validation, 12 held-out). The repository
(Knowledge) is data: term-to-concept entries and two inclusion rules,
each with its source and version; a scripted solver reads it. The
learners (Learners) are fixed code; their diagnoses are scripted and,
one time in four, wrong by rule: a concept labeled as another, which
joins two concepts when the label is taken. Results over seeds are
summed (8 in experiments 22 to 24).

- **The harness (20).** A composed program, Recursa's REPL, reads a
  fifth of the input tokens a call per operation reads, for the same
  answers, and less as results grow longer. Knowing only the synonyms
  answers fewer held-out tasks than knowing nothing: a wider search
  with nothing to rule out what it finds.
- **Bootstrapping (21).** An index built from the engagement records
  halves what searches list and changes no answer, as the paper found,
  but the tokens barely move, since reading the index is a turn. An
  index read off the documents' keywords lists more than none and
  costs 23 of 60 answers once scope has been learned: a bootstrap that
  reads the materials at face value can undo learning.
- **Validation (22).** Perfect diagnoses learn every task in 5 rounds.
  With wrong ones, what validation reliably buys is fewer regressions
  (65, 42, 20, then none) and what it costs is tokens (up to 3.4
  times); held-out success is within noise for every way (82 to 87 of
  96). The strictest stalls: a wrong label that breaks nothing alone is
  accepted, and later the correct edits that would expose it break
  passed tasks and are refused. A validator that only forbids
  regressions protects a latent error. With 4 seeds the ranking on
  held-out tasks came out reversed; 8 showed it was noise.
- **Split learners (23), a negative result.** No split answers more
  held-out tasks than one learner, at equal rounds or at equal tokens.
  Leaves are faster early (about 9 times the training tasks after 2
  rounds), because L leaves diagnose 4 L failures a round, but with 36
  tasks one learner is not short of rounds. What makes split learners
  pay in the paper, a model's context too small for all the failures,
  is not modeled. Leaves waste work: duplicates grow with the leaves
  (37 to 321), unchecked merges regress and conflict, 27 leaves stall.
  Reflection that remembers rejected edits forever costs a single
  learner 32 training and 9 held-out tasks: an edit refused for the
  moment is refused for good.
- **Merging (24).** A regression suite (the training tasks answered
  before the leaves learned) stops every regression, by construction,
  but what it costs depends on the tree. Checking the whole merge is
  worst: one bad leaf loses every leaf's learning. Checking child by
  child beats union with 8 small leaves (87 against 84 held-out) at
  2.9 times the tokens, and loses to union with 2 large ones, where a
  refused leaf is half of what an epoch learned and is refused again.

## Across the experiments

- **The economics decide.** Every improvement is a cost now for a
  saving later. Whether it pays depends on reuse (05), on how close new
  work is to old (06), on the price of context (02) and on the cost of
  checking (03, 07), more than on whether the harness can improve.
- **How to improve is the main lever.** The same loop with different
  settings ranged from 32% cheaper than not evolving to 2.7 times dearer
  (04). Settings that suit one stream fail on another (02, 06).
- **Verification is the dominant cost at small scale.** Reviews rerun
  work; reusing runs the world makes redundant helped (the Guardian's
  shadow layer reuses its regression runs), and caching the running
  policy's measured cost would help more. A record of attempts saves
  verification in another way: proposing the tool known to work for a
  recurring problem, rather than a lagging partial one, cut review
  tokens by 27% (11).
- **Memory has its own economics.** The record is read at every
  revision and never pruned in SIM; reading it cost 2% here at 100
  tokens an attempt and more than it saved at 3000. A capped record
  forgot a route and spent 10% more (11). What to keep, like what
  tools to keep in the prompt (02), depends on prices and recurrence.
- **A model is one more proposer.** Recorded once and replayed, real
  proposals went through the same loop, Guardian and cost meter as the
  synthesizer's, deterministically (10). The proposer's quality moved
  production; its error rate moved the cost of review.
- **Checking has a shape.** Validating edits (22) and checking merges
  (24) both trade regressions for tokens, and both can refuse what is
  right: a check that only forbids regressions cannot see a latent
  error and blocks the edit that would expose it. How much a check
  loses depends on how much it refuses at once.
- **More seeds than seem needed.** At this size one task is several
  points; experiment 22's ranking reversed between 4 seeds and 8.
- **Policy as data works without `execute`.** Tools, optimizers and
  context rules were all arrays read by fixed code; the guardian, the
  journal and the cost meter stayed out of the policy's reach (plan
  A1, A8).

## Limits

- One small, deterministic world, a scripted model that is always
  right, and costs that are assumptions (shown in each program).
- Candidates come from a fixed synthesizer, except in experiment 10;
  the defective ones in experiment 07 were written by hand.
- Experiment 10's models propose one tool before each batch, from one
  prompt, recorded once a configuration; the work is still the
  scripted expert's, and the world's prices are not the local models'.
- At this scale a review costs as much as several batches of work, so
  results about verification would shift with more work between
  revisions.
- H4 and H8 need a model writing X_eTaL policies, against an
  unstructured arm; H5's rate needs the same.
- Experiments 20 to 24 script the learners: one kind of wrong
  diagnosis, at one rate; no context limit; exact references for every
  training task, and exact practice tasks.
- Experiment 11's problem is a number read from the journal, matched
  exactly; SIM's is a hypothesis a model writes and matches, and a
  wrong match is a failure this world cannot have.

## Live pages

Experiments 01, 04, 05, 10, 11 and 24 (Recursa's learners, one seed at
a time) run in the browser, computed by the same
X_eTaL programs: <https://softwarewrighter.github.io/X_eTaL-RSI/>.
