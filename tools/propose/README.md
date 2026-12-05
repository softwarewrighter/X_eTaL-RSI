# propose

The recording harness of experiment 10: it asks a small local model,
served by llama.cpp's `llama-server`, for one Workshop tool before each
revision, and records the exchange so that the experiment can replay it
without a model (plan A3).

For each revision it:

1. reads the window of work the revision learns from (the output of
   `experiments/10-small-models/traces.xtl`: a row per task, the batch
   the revision comes before, the task and its op codes);
2. writes the prompt: the actions by name, what a tool is, the window's
   tasks as action names, and a request to end with a line
   `TOOL: action action ...`;
3. asks `/v1/chat/completions` at temperature 0 and seed 1 (or
   `--temperature` and `--seed`), up to `--max-tokens` tokens (4096 by
   default; the models think first);
4. reads the tool from the answer's last `TOOL:` line (`src/parse.rs`:
   names matched without case, separators ignored).

An answer is usable when every word names an action and the tool
fits the replay table (8 ops). Tools that deliver, look, or have
fewer than 2 ops are kept as answered, so that the Guardian can reject
them.

```
propose record --traces FILE --label NAME [--url URL] [--loops N] [--max-tokens N]
               [--temperature T] [--seed S] --out DIR
propose table DIR/NAME.jsonl
```

`record` writes two files:

- `NAME.jsonl` has one line per revision with the label, batch, model
  file, loop count, temperature, seed, prompt, answer, finish reason,
  prompt and completion tokens, seconds, status (`ok`, `no-tool`,
  `unknown-action`, `too-long`) and ops.
- `NAME.txt` is the replay table: 12 rows of 8 ops (the tool proposed
  before each batch, zeros for none), then 12 rows of status code,
  completion tokens and tenths of a second.

`table` builds the replay table again from a `.jsonl` file, parsing the
answers anew.

`scripts/record-models.sh` records every configuration of the
experiment. It starts and stops the server for each model and loop
count, and needs a llama.cpp with Ouro support (ggml-org/llama.cpp
PR 29823) and the GGUF files. The gate never runs it. `cargo test`
checks the parser and the prompt.
