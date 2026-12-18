# 28 X_eTaL coding

A small local model writes X_eTaL functions, with the compiler, the
type checker and tests as its feedback, and writes itself a lesson
after each training task it got wrong. Do the lessons stop it from
repeating a class of mistakes on tasks it has not seen? Its own
lessons do not: they are vague and partly wrong. Two fixes are tried:
lessons the compiler checks (the model's, as a rule with a wrong and a
right example), and lessons compiled from the errors met (a fixed rule
for each error kind, no model).

The answers are real model output (Qwen3-1.7B, Q8_0, run locally by
llama.cpp), asked once and recorded, as in experiment 10; this is not a
simulation: the programs, errors and tests are real too. Nothing in
the gate calls a model: `28-xetal-coding.xtl` replays the tables of
outcomes, and `tools/coder check` reruns every recorded program and
lesson check through `bin/xetal` to confirm each outcome is still what
was recorded.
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
4. **Lessons**, one way per recording:
   - **self** (`rec/qwen3-17`): after a training task with a failed
     attempt, the model is shown the exchange and asked for a one-line
     `LESSON:`; a new one is kept and goes into every later prompt.
   - **checked** (`rec/qwen3-17-checked`): the model is asked for three
     lines, `LESSON:`, `WRONG:` (an expression making the mistake) and
     `RIGHT:` (the same, corrected). The compiler checks them: the
     WRONG example must fail with an error the task met, the RIGHT one
     must run. A lesson failing the check is not kept; the model is
     told why and gets one second try. (A task that failed with no
     error, only wrong answers or no program, gets no lesson: there is
     nothing to check it against.)
   - **compiled** (`rec/qwen3-17-compiled`): no lesson from the model.
     `rules.txt` holds a rule for each error kind the self recording's
     training met (7 kinds), written from what the error means, each
     with a wrong and a right example; `coder rules`, in the gate,
     checks that every wrong example fails with its kind and every
     right one runs. These lessons are given, not learned: what is
     learned from the record is which ones apply.
5. **Arms.** The held-out tasks with no lessons (none) and with the
   lessons from training (learned), from the self recording; with the
   lessons that passed the check (checked); with the compiled rules
   (compiled).

`scripts/record-coder.sh LABEL` (`just record-coder LABEL`, labels
`qwen3-17`, `qwen3-17-checked`, `qwen3-17-compiled`) recorded them on
an M1 Max with 64 GB, in about 73, 85 and 29 minutes of model time.
Each `rec/LABEL.jsonl` keeps every exchange (prompt, reply, reasoning,
code, outcome, feedback, lesson and its check, tokens, seconds);
`rec/LABEL.txt` is the table replayed. The first recording's feedback
names the temporary file its attempts ran in; the later ones run in
the scratch directory and name `attempt.xtl` alone.

## Results

| Phase | First-attempt passes | Passes within 3 | First attempts in a training class | Retries failing as before | Syntax errors | Prompt tokens |
| ----- | -------------------- | --------------- | ---------------------------------- | ------------------------- | ------------- | ------------- |
| train (self) | 3 of 12 | 3 | 9 | 7 of 18 | 9 | 31053 |
| none | 3 of 12 | 4 | 8 | 15 of 17 | 15 | 27021 |
| learned | 4 of 12 | 4 | 6 | 12 of 16 | 9 | 32310 |
| train (checked) | 3 of 12 | 4 | 9 | 13 of 17 | 12 | 26213 |
| checked | 3 of 12 | 4 | 8 | 13 of 17 | 15 | 26007 |
| compiled | 4 of 12 | 6 | 5 | 4 of 15 | 1 | 39164 |

Training failed in six classes (no program, adjacent values, syntax,
type, symbol needs a left argument, another error); the model wrote 9
lessons, 8 of them new.

- **Its own lessons: no.** With them the model passed the same 4 held-out tasks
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
- **Checked: the compiler keeps none of its lessons.** Of 14 tries
  (two on each of 7 tasks) 13 have a RIGHT example that fails, and one
  has no examples. On 5 of the 7 tasks the RIGHT example is the WRONG
  one unchanged (`r_ev x [1]` for both; `(x m_od 2 == 0) ? x : 0` for
  both): the model cannot say what its mistake was, which is why its
  lessons are vague. Told why the check failed, it gave the same pair
  again on 5 of 7. So checking removes the wrong lessons, all of them,
  and the checked arm is held out with no lessons. Its first attempts
  are the none arm's, answer for answer (the same prompt at temperature
  0); its retries differ a little, their feedback naming the file
  without its temporary directory.
- **Compiled: the class of mistake stops.** With a rule and two
  examples for each error met in training, no held-out first attempt
  fails on syntax (5 of 12 without lessons), and syntax errors in all
  attempts fall from 15 to 1; `{ x, y -> x * y }` is gone and
  `u:t_imes` passes at the first attempt. It passes 6 held-out tasks
  within 3 attempts, against 4 in every other arm, and retries rarely
  repeat the class just failed (4 of 15). The failures left are wrong
  answers (6) and no program (7); it loses `u:t_riangle`, which the
  other arms pass. The rules make prompts 45% longer than none.

## Limits

- One model, one sample of each task at temperature 0. The differences
  between the arms are a task or two and could be noise.
- The compiled rules were written by hand, by someone who knows the
  language and had read the training failures (not the held-out ones);
  they are the harness's knowledge, not the model's. Whether a model
  can write such rules from the record, if checked, is open: this one
  could not write a single checked example.
- The check asks only that the examples fail and run as they say; a
  lesson's sentence is not checked, and a lesson that passed could
  still mislead.
