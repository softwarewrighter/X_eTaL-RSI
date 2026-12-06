# 10 Small models

Real local models propose the tools: asked once, recorded, and
replayed through the same improvement loop and Guardian as the scripted
synthesizer.

The proposals are real model output, from Ouro and Qwen3 run locally by
llama.cpp. Everything else is the deterministic simulation of the
other experiments: the Workshop world, its expert doing the work, and
the token prices. The replay runs with no model and no network, so
the result is checked again by every gate. It shows what these models
proposed for this prompt and this work, once each, at temperature 0;
it is not a benchmark of the models.

## Question

Exo reports that a smaller model benefited little from improving its
own harness (a capability threshold), and that its default guardian
checks only that a replacement builds. Here:

- can a small local model read a window of recent work and propose a
  tool that saves calls?
- does Ouro's loop count, the number of times its layers run for each
  token, act as a compute dial for that?
- what does the layered Guardian do with real proposals, against
  Exo's default of accepting whatever builds?

## Method

The work is experiment 03's: twelve batches of three tasks, the recipe
shifting at batches 5 (two wood) and 9 (two ore). Before each batch
from the second on, the optimizer asks for one tool (k 1) learned from
the last 6 tasks.

1. **Prompts.** `traces.xtl` prints each revision's window: the ops of
   its tasks. Tools change how many calls a task takes, never which ops
   it runs, so the windows, and the prompts, are the same for every arm.
2. **Recording.** [`tools/propose`](../../tools/propose/README.md)
   turns a window into a prompt (the actions by name, what a tool is,
   the tasks as action names, and a request to end with
   `TOOL: action ...`). It asks llama-server at temperature 0 and seed
   1, up to 4096 tokens, and parses the last `TOOL:` line into op
   codes. `scripts/record-models.sh` ran it for each configuration on
   an M1 Max with 64 GB. Every exchange is kept in `rec/LABEL.jsonl`
   (prompt, answer, tokens, seconds, settings); `rec/LABEL.txt` is the
   table replayed.
3. **Replay.** [Evolve](../../libs/Evolve/docs/README.md)'s `r_eplay`
   takes the table in place of the synthesizer. The Guardian reviews
   each proposal like any other.

The models:

| Label | Model | Loops |
| ----- | ----- | ----- |
| ouro14-l1, -l2, -l4 | Ouro-1.4B-Thinking, Q8_0 | 1, 2, 4 |
| ouro26-l2, -l4 | Ouro-2.6B-Thinking, Q8_0 | 2, 4 |
| qwen3-17 | Qwen3-1.7B, Q8_0 (the control: a stock model) | none |

Ouro (ByteDance Seed, arXiv 2510.25741) is a looped language model.
Its stack of layers runs several times for every token (4 in training),
and the count is set when the model is loaded. It runs on a llama.cpp
built from the Ouro support of ggml-org/llama.cpp pull request 29823,
not merged when this was recorded.

Arms, all on the same work and prices as experiment 03 (a call 500
tokens, a tool's schema 20 in every prompt, writing a tool 1500):

| Arm | Tools from | Guardian |
| --- | ---------- | -------- |
| fixed | none | none |
| synth | the journal's best sequence (Policy's `s_ynthesize`) | all six layers |
| each model | its recorded proposals | all six layers |
| synth, each model, builds | the same | layer 1 only: accepted if it builds |

A model's answer is usable when its `TOOL:` line names only actions and
fits 8 ops. Tools that deliver, or are too short, are kept for the
Guardian to judge.

## Run

The page, [live](https://softwarewrighter.github.io/X_eTaL-RSI/10-small-models/),
replays any recording in the browser against the fixed harness and the
synthesizer, with as many guardian layers as the reader chooses, and
shows every answer with its verdict and the end of its reply.

```bash
just run-exp 10          # the replays and their checked claims (no model)
just test-exp 10         # check its baselines (all three programs)
just record-models       # record again (needs llama.cpp with Ouro and the models; about 90 minutes on an M1 Max, the sampled ones included)
```

## Results

What each model proposed, before batches 2 to 12 (the work's routes:
one wood and one ore a device in batches 1 to 4, two wood in 5 to 8,
two ore in 9 to 12):

| Model | Usable | What it proposed |
| ----- | ------ | ---------------- |
| Ouro-1.4B, 1 loop | 0 of 11 | nothing: every answer ran to 4096 tokens, falling into repetition |
| Ouro-1.4B, 2 loops | 0 of 11 | nothing: every answer ran to 4096 tokens |
| Ouro-1.4B, 4 loops | 7 of 11 | the one-of-each route; two wood from batch 9, two ore from 11 |
| Ouro-2.6B, 2 loops | 10 of 11 | the one-of-each route; two wood at 8 to 10, two ore at 12 |
| Ouro-2.6B, 4 loops | 10 of 11 | the one-of-each route; two wood at 7 to 9, two ore at 11 and 12 |
| Qwen3-1.7B | 11 of 11 | mostly the one-of-each route followed by go-store |

Ouro-2.6B at 4 loops failed once: at batch 10 it ran out of tokens
mid-reasoning, and the last `TOOL:` line was one it was weighing, not
an answer (counted as an unknown action). Qwen3's tools end at the
store, which wastes a trip for every device but the last; they build,
but they are worse than the running harness.

The replay (tokens; all 36 tasks done in every arm):

| Arm | Production | Writing | Review | All | Accepted |
| --- | ---------- | ------- | ------ | --- | -------- |
| fixed | 336000 | 0 | 0 | 336000 | 0 |
| synth | 173880 | 6000 | 203000 | 382880 | 4 |
| Ouro-1.4B, 4 loops | 239400 | 4500 | 168680 | 412580 | 3 |
| Ouro-2.6B, 2 loops | 230040 | 6000 | 234200 | 470240 | 3 |
| Ouro-2.6B, 4 loops | 197280 | 6000 | 207680 | 410960 | 4 |
| Qwen3-1.7B | 253440 | 16500 | 675160 | 945100 | 3 |
| synth, builds | 173880 | 6000 | 0 | 179880 | 4 |
| Ouro-1.4B, 4 loops, builds | 239400 | 4500 | 0 | 243900 | 3 |
| Ouro-2.6B, 2 loops, builds | 230040 | 6000 | 0 | 236040 | 4 |
| Ouro-2.6B, 4 loops, builds | 197280 | 6000 | 0 | 203280 | 4 |
| Qwen3-1.7B, builds | 295560 | 12000 | 0 | 307560 | 8 |

Ouro-1.4B at 1 and 2 loops proposed nothing, so they ran as the fixed
harness.

What the models spent answering (11 questions each; not in the table
above, which prices the world's model):

| Model | Completion tokens | Seconds | Tokens a second |
| ----- | ----------------- | ------- | --------------- |
| Ouro-1.4B, 1 loop | 45056 | 408 | 110 |
| Ouro-1.4B, 2 loops | 45056 | 744 | 61 |
| Ouro-1.4B, 4 loops | 33451 | 1130 | 30 |
| Ouro-2.6B, 2 loops | 14861 | 518 | 29 |
| Ouro-2.6B, 4 loops | 19137 | 1315 | 15 |
| Qwen3-1.7B | 28984 | 329 | 88 |

The claims, checked by the program:

1. Every arm does every task.
2. Ouro-1.4B answers nothing usable below 4 loops, its trained depth.
3. Ouro-2.6B: 4 loops take more than twice the time of 2.
4. Ouro-2.6B at 4 loops proposes the tools that save the most of any
   model (production 197280).
5. Guarded, no arm spends less than the fixed harness: at this scale,
   reviews cost more than tools save (as in experiment 03).
6. Accepted if they build, every model with usable answers beats the
   fixed harness.
7. Accepted if they build, the synthesizer (the journal's best
   sequence, counted) beats every model.
8. Qwen3-1.7B answers every time, and most of its tools fail review (8
   of 11, at layers 5 and 6).
9. The Guardian keeps Qwen3's tools out of production (253440 guarded,
   295560 accepted if they build).
10. Reviewing Qwen3's proposals costs the most of any arm (675160).

What it means:

- **A threshold, and a dial.** Below its trained depth the 1.4B Ouro
  could not finish thinking, and at 4 loops it proposed a usable tool
  7 times in 11. The 2.6B model was usable at 2 loops, and at 4 loops
  it followed the shifting work a batch sooner and saved the most, at
  2.5 times the time. Exo's capability threshold shows here as a
  property of compute per token as well as of size.
- **Fluent is not useful.** The stock Qwen3 answered every time, in
  the right form, faster than any Ouro. Its tools mostly made things
  worse. Accepted if they build, eight of its proposals ran and cost
  production; the layered Guardian kept them out, but reviewing so
  many bad proposals made its guarded arm the most expensive of all.
- **Counting still wins here.** The synthesizer, which counts the
  journal's sequences, beat every model. The models read the same
  window as text and did worse; their place is where the best tool is
  not a counted n-gram.
- **The price of thinking.** Every model spent more tokens answering
  than the world charges for writing a tool (1500), on average, except
  Ouro-2.6B at 2 loops (1351 a question). In this world the model's own
  tokens are free (local), but they are time: up to 22 minutes for 11
  questions.

### Sampled

Greedy decoding is known to make small thinking models repeat
themselves (Qwen3's guidance for thinking is temperature 0.6). So the
models at 2 and 4 loops were asked again at temperature 0.6, seed 1
(`sampled.xtl`, recordings `rec/*-t06`). That changed more than the
decoding. Sampled, the Ouro models mostly answered at once, without
reasoning first: tens of tokens where greedy decoding wrote thousands,
with some answers that are no tool at all (`TOOL: stop`, or
gather-wood twenty-five times).

| Model | Usable, greedy | Usable, sampled | Tokens, greedy | Tokens, sampled | Production, greedy | Production, sampled |
| ----- | -------------- | --------------- | -------------- | --------------- | ------------------ | ------------------- |
| Ouro-1.4B, 2 loops | 0 | 4 | 45056 | 1158 | 336000 | 244080 |
| Ouro-1.4B, 4 loops | 7 | 11 | 33451 | 603 | 239400 | 286200 |
| Ouro-2.6B, 2 loops | 10 | 9 | 14861 | 4192 | 230040 | 318660 |
| Ouro-2.6B, 4 loops | 10 | 7 | 19137 | 5487 | 197280 | 282000 |
| Qwen3-1.7B | 11 | 10 | 28984 | 28443 | 253440 | 286200 |

Production is with all six guardian layers. Checked by the program:

1. Sampled, Ouro-1.4B at 2 loops answers 4 times in 11; greedy, never.
2. Sampled, every Ouro answers in under a third of its greedy tokens.
3. Where Ouro reasoned its way to an answer greedily, its sampled tools
   save less.
4. Guarded, no sampled arm spends less than the fixed harness.

Thinking pays here: the answers written after reasoning gave the
better tools, and the price is time. Qwen3 reasoned either way, and
its tools stayed poor.

## Limits

- One recording a configuration and temperature. At temperature 0.6
  the Ouro models mostly skipped their reasoning, so the two
  recordings compare reasoning with none as much as greedy decoding
  with sampling; a single seed says nothing of the spread.
- One prompt. Another wording, examples in the prompt, or a grammar
  that forces a well-formed answer would change what is usable.
- Ouro runs on unmerged llama.cpp support; the numbers are those of
  that build (branch pr-29823-ouro at 3b6e334e4), quantized to Q8_0.
- The models are asked for one tool; the synthesizer could have been
  asked for more, and the model's tool is used as given (no repair).
- The world's prices are the simulation's, not the local models'.
