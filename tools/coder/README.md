# coder

The recording harness of experiment 28: a small local model, served by
llama.cpp's `llama-server`, writes X_eTaL functions with the pinned
X_eTaL and the tests as feedback, and writes itself lessons. Every
exchange is recorded, so that the experiment can replay it without a
model (plan A3), and every recorded program can be run again.

```
coder record --tasks FILE --primer FILE --label NAME --out DIR
             [--mode self|checked|compiled] [--rules FILE --from RECORD.jsonl]
             [--url URL] [--xetal BIN] [--attempts N] [--max-tokens N]
coder check --tasks FILE [--xetal BIN] RECORD.jsonl ...
coder suite --tasks FILE [--xetal BIN]
coder rules --rules FILE [--xetal BIN]
coder table RECORD.jsonl
```

The task suite (`experiments/28-xetal-coding/tasks.txt`) gives each
task a function to write (its name and what it does), its tests (an
expression and the line it must print) and a reference solution the
model never sees. The primer (`primer.txt`) is a page of X_eTaL's
rules and built-ins, at the start of every prompt.

`record --mode self` (the default) runs three phases, at temperature 0 and seed 1, up to
`--max-tokens` tokens a reply (8192: the models think first):

1. **train**: the training tasks in order. A task's prompt is the
   primer, every lesson so far and the task. The answer's code (its
   last fenced block, or the bare reply) is run with the tests by the
   pinned X_eTaL (`bin/xetal`; 10 seconds at most). If it fails, the
   model is shown the error (X_eTaL's first lines) or which test printed
   what, and tries again, up to `--attempts` (3) attempts. After a task
   with a failed attempt, the model writes a lesson (`LESSON: ...`, a
   general rule), added to the lessons if new.
2. **none**: the held-out tasks with the primer only.
3. **learned**: the held-out tasks with the primer and every lesson.

`--mode checked` trains the same way, but asks for a lesson in three
lines: `LESSON:` (the rule), `WRONG:` (an expression making the
mistake) and `RIGHT:` (the same, corrected). Each example is run on its
own; the lesson is kept, shown as "RULE Wrong: `W`. Right: `R`.", only
if WRONG fails with an error kind the task met and RIGHT runs. If not,
the model is told why and tries once more. A task that met no error
gets no lesson. The held-out tasks then run with the lessons kept
(phase **checked**).

`--mode compiled` asks the model for no lesson: the held-out tasks
(phase **compiled**) carry the rules of `--rules` (e.g.
`experiments/28-xetal-coding/rules.txt`: `rule KIND`, then `text:`,
`wrong:`, `right:` lines) for the error kinds met in the training of
the recording `--from`, in the order first met.

An attempt's outcome is a class: pass, no program (an empty reply),
wrong answer, or the error's kind as X_eTaL names it, grouped
(`src/run.rs`): adjacent values, syntax, unknown name, type, rebind,
a symbol without a left argument, other error, timeout.

`record` writes two files:

- `NAME.jsonl` has one line per exchange: the label, model, phase,
  task, attempt (0 for a lesson), lessons in the prompt, the prompt
  (the last message sent), reply, reasoning, finish reason, prompt and
  completion tokens, seconds, the code, its class, X_eTaL's error kind,
  the feedback given, the lesson kept, and for a checked lesson its
  WRONG and RIGHT examples and its verdict (`kept`, or why not).
- `NAME.txt` is the replay table: a row per exchange (phase, 1 to 5
  for train, none, learned, checked, compiled; task, attempt, class (a
  lesson: 1 kept, 2 failed its check), lessons, prompt tokens,
  completion tokens, tenths of a second).

`check` runs every recorded program and lesson check again and fails
if an outcome differs (the gate runs it: a move of the X_eTaL pin that changes what
a recorded program does is found). `suite` checks that every
reference passes its tests; `rules` that every rule's wrong example
fails with its kind and its right one runs. `table` builds the replay table again.

`scripts/record-coder.sh` (`just record-coder`) starts and stops the
server and records; the gate never runs it. Programs written by the
model run on this machine, in a scratch directory (their errors name
the file alone), with nothing on
standard input; X_eTaL is pure apart from a few file and terminal
built-ins, which the primer does not mention. `cargo test` checks
the suite's and the rules' readers, the classes, the prompt and the
readers of code and lessons.
