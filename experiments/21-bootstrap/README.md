# 21 Bootstrap

A navigation index and practice tasks built from the corpus before any
learning: what the index saves in search, and what it does to accuracy.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
its 60 tasks and the scripted solver ([Knowledge](../../libs/Knowledge/docs/README.md)).
The model's tokens are priced, not measured; the indexes are built by
code from the corpus's columns, not written by a model.

## Question

Recursa (arXiv 2611.04035) bootstraps its repository from the domain's
materials before learning: a navigation index (where things are) and
practice tasks. Its ablation found that bootstrapping cut search cost
while barely moving accuracy. Does an index here cut what the solver's
searches list, and does it change any answer? Does it matter what the
index is read from?

## Method

Two indexes, each a set of Knowledge entries the solver reads a group
at a time (an operation of its own, before the searches; every search
after it lists only what the index lists for the task's group):

| Index | Read from | Lines | Lines a group |
| ----- | --------- | ----- | ------------- |
| records | the engagement records: a group's matters | 12 | 3 |
| keywords | the documents' keywords: each document under the group they name | 120 | about 30 |

Each runs with no other knowledge and with all 26 given entries (the
24 terms and both rules), six repositories in all. Measured: tasks
answered exactly, the lines (documents and index lines) listed by the
reads and searches of the 60 tasks, and turns and input tokens with a
call per operation and composed (experiment 20's prices).

Practice tasks: 40 drawn from the documents as the 60 are, from the
next seeds (Corpus's `p_ractice`). One that asks what a held-out task
asks (the same concept, group and type) would leak the held-out answer
into learning, so it is dropped. Their answers are exact here; a
model's practice tasks would not be.

## Run

```bash
just run-exp 21          # the experiment and its checked claims
just test-exp 21         # check its baseline
```

## Results

| Repository | Of 60 | Of 12 held-out | Lines listed | Turns, a call per operation | Input, a call per operation | Input, composed |
| ---------- | ----- | -------------- | ------------ | --------------------------- | --------------------------- | --------------- |
| none | 7 | 4 | 425 | 214 | 138430 | 55410 |
| none + records | 9 | 4 | 322 | 274 | 167480 | 56160 |
| none + keywords | 7 | 4 | 1982 | 274 | 345860 | 56310 |
| all 26 | 60 | 12 | 992 | 394 | 484920 | 91740 |
| all 26 + records | 60 | 12 | 503 | 454 | 480520 | 92640 |
| all 26 + keywords | 37 | 9 | 2155 | 454 | 802780 | 91950 |

- The records' index halves what the searches list with all 26
  entries (992 to 503 lines) and changes no answer: search cost falls,
  accuracy does not move, as in the paper. With no knowledge it lists
  a quarter less and answers 2 more tasks (7 to 9): searching within
  the group's matters drops documents whose keywords name the group
  but whose matter is another's. None of them is held-out.
- The tokens do not follow the lines. Reading the index is a turn,
  and with a call per operation every turn rereads the prompt and all
  before it: with all 26 entries the input falls by under 1% (484920 to
  480520), and with nothing known it rises by a fifth. Composed, the
  read is one more operation in the program: slightly more input.
  An index pays in tokens only when searches list much more than the
  read costs, as with longer results (experiment 20).
- What the index is read from matters. An index read off the keywords
  is ten times larger, a group's lines are a quarter of the corpus,
  and it lists more than no index at all. With no knowledge it changes
  no answer (the solver scopes by keywords anyway); once the solver
  scopes by the matter's group (rule 1), it hides every document whose
  keywords name another group: 60 tasks answered become 37, and 12
  held-out become 9. A bootstrap that reads the materials at face value
  can undo what was learned.
- Practice tasks: of 40 drawn, 7 ask what a held-out task asks and are
  dropped; of the 33 kept, the solver answers 6 with nothing known and
  all 33 with the 26 entries. They are the extra failures a learner
  can learn from (experiment 22).

Seven claims are checked by the program (`k:t_est`) and pass.

## Limits

- The solver is scripted and always uses an index it has; a model
  might skip it, or misread it.
- An index line is priced as a listed document (30 tokens). A
  cheaper line favors the index.
- The indexes are exact readings of the corpus's columns. A model's
  index would be partial, and its practice tasks' answers could be
  wrong; neither is simulated.
- One corpus, one seed.
