# 28 X_eTaL coding

A small local model writes X_eTaL functions, with the compiler, the
type checker and tests as its feedback, and writes itself a lesson
after each training task it got wrong. Do the lessons stop it from
repeating a class of mistakes on tasks it has not seen?

The answers are real model output (Qwen3-1.7B, Q8_0, run locally by
llama.cpp), asked once and recorded, as in experiment 10; this is not a
simulation: the programs, errors and tests are real too. Nothing in
the gate calls a model: `28-xetal-coding.xtl` replays the table of
outcomes, and `tools/coder check` reruns every recorded program
through `bin/xetal` to confirm each outcome is still what was recorded.
It shows what this model did for these tasks, once, at temperature 0;
it is not a benchmark of the model.

## Method

1. **Tasks.** `tasks.txt` has 24 small functions (`u:d_ouble`,
   `u:m_ean`, `u:f_act`, ...): 12 to train on, then 12 held out, each
   held-out task paired by skill with a training one (`u:t_otal` with
   `u:p_roduct`, `u:e_vens` with `u:o_dds`, `u:p_lus` with `u:t_imes`).
   Each has a sentence, tests with their expected output, and a
   reference solution that passes them (`coder suite`, in the gate).
2. **Prompt.** `primer.txt`, one page of X_eTaL's rules and built-ins,
   then any lessons, then the request: the function's name, the
   sentence, one test, "answer with its definition only".
3. **Attempts.** [`tools/coder`](../../tools/coder/README.md) asks
   llama-server (temperature 0, seed 1, up to 8192 tokens, thinking
   on), takes the code from the reply, runs it with the tests and
   classes the outcome: pass, no program, wrong answer, or the error's
   class (syntax, type, adjacent values, symbol needs a left argument,
   another error, ...). A failure's feedback, the first lines of the
   error or which test printed what, goes into the next prompt; a task
   gets 3 attempts.
4. **Lessons.** After a training task with a failed attempt, the model
   is shown the exchange and asked for a one-line `LESSON:`; a new one
   is kept and goes into every later prompt.
5. **Arms.** The held-out tasks are asked twice: with no lessons
   (none) and with the lessons from training (learned).

`scripts/record-coder.sh qwen3-17` (`just record-coder`) recorded it
on an M1 Max with 64 GB, in about 73 minutes of model time. `rec/qwen3-17.jsonl`
keeps every exchange (prompt, reply, reasoning, code, outcome,
feedback, lesson, tokens, seconds); `rec/qwen3-17.txt` is the table
replayed.

## Results

| Phase | First-attempt passes | Passes within 3 | First attempts in a training class | Retries failing as before | Prompt tokens |
| ----- | -------------------- | --------------- | ---------------------------------- | ------------------------- | ------------- |
| train | 3 of 12 | 3 | 9 | 7 of 18 | 31053 |
| none | 3 of 12 | 4 | 8 | 15 of 17 | 27021 |
| learned | 4 of 12 | 4 | 6 | 12 of 16 | 32310 |

Training failed in six classes (no program, adjacent values, syntax,
type, symbol needs a left argument, another error); the model wrote 9
lessons, 8 of them new.

- **No.** With its lessons the model passed the same 4 held-out tasks
  within 3 attempts as without them. It passed one more at the first
  attempt and made a training-class mistake on 6 first attempts rather
  than 8, a difference of two tasks in one sample of twelve.
- **The lessons are generic and partly wrong.** "Always ensure that
  function definitions and expressions are correctly formatted";
  "Always quote built-in functions when defining them". None names the
  mistake that was made.
- **The mistakes are borrowed from other languages**, and repeated:
  parameters separated by a comma (`{ x, y -> x * y }`, a bad lambda,
  in every attempt at `u:t_imes` in both arms), C's `c ? a : b`, a
  filter written as `x r_/ { ... }`, arguments in the wrong order
  (`x t_ake 2`). The error points at the place; the next attempt
  usually makes the same mistake again (on the held-out tasks, 27 of
  33 retries).
- **Thinking runs out.** 16 of 87 attempts gave no program: the
  reasoning used all 8192 tokens.

## Limits

- One model, one sample of each task at temperature 0. The differences
  between the arms are a task or two and could be noise.
- A lesson is the model's own one-line summary; nothing checks it
  against the error, and nothing removes a wrong one. Experiments 27, 40
  and 41 compile knowledge from records instead; this one asks whether the
  model itself can.
- The recorded feedback names the temporary file the attempt ran in;
  the check compares the outcome's class and kind, not that text.
