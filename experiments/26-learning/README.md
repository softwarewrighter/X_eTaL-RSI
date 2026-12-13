# 26 Learning to learn

What a learner remembers of its own rejected edits: nothing, every
rejection for good, only those that broke a passed task, only those
whose task did not improve, or every rejection until the repository
changes. Against Saga 6's learner, at equal rounds and equal tokens.

A deterministic simulation: the firm ([Corpus](../../libs/Corpus/docs/README.md)),
the scripted solver ([Knowledge](../../libs/Knowledge/docs/README.md))
and scripted learners ([Learners](../../libs/Learners/docs/README.md))
whose diagnoses are wrong one time in four by rule, not by a model.
Tokens are priced, not measured.

## Question

Experiment 23 found that reflection, remembering every rejected edit
and never proposing it again, costs a single learner 32 training and 9
held-out tasks: an edit rejected for the moment stays refused. Does a
memory that records why an edit was refused, or forgets when the
repository changes, keep what memory saves without that loss? Does any
memory let a learner answer more?

## Method

A memory entry records why its edit was refused: 1, its task did not
improve; 2, it broke a passed task. Learners' `reflect` field chooses
what is remembered:

| Memory | Remembered |
| ------ | ---------- |
| none | nothing (Saga 6's learner) |
| every rejection | every rejected edit, for good (experiment 23's reflection) |
| broke | only edits that broke a passed task, for good |
| did not improve | only edits whose task did not improve, for good |
| until an edit is kept | every rejected edit, retired once an edit is kept |

Each with one learner and with 4 leaves at random (merged by union).
Everything else is experiment 23's: from nothing, 5 epochs of 2
rounds, 4 diagnoses a round, an edit kept if its task improves and
none of the leaf's passed tasks breaks. 8 seeds of which diagnoses are
wrong; results summed. Equal tokens: Saga 6's learner of the same
shape, once it has spent what an arm spent.

## Run

```bash
just run-exp 26          # the experiment and its checked claims (about 2 minutes)
just test-exp 26         # check its baseline
```

## Results

Summed over the 8 seeds:

| Memory | One learner: held-out | training | tokens | 4 leaves: held-out | training | tokens | stalls |
| ------ | --------------------- | -------- | ------ | ------------------ | -------- | ------ | ------ |
| none | 91% | 98% | 100% | 89% | 97% | 100% | 26 |
| every rejection | 82% | 87% | 89% | 88% | 94% | 91% | 52 |
| broke | 90% | 96% | 88% | 88% | 95% | 93% | 38 |
| did not improve | 82% | 87% | 101% | 89% | 97% | 98% | 42 |
| until an edit is kept | 91% | 98% | 95% | 89% | 97% | 95% | 25 |

(Held-out of 96, training of 288, tokens over the same shape's
learner remembering nothing.)

- The harm experiment 23 found is in one kind of memory. Remembering
  only edits whose task did not improve costs one learner as much as
  remembering everything (82% held-out, 87% training): those are the
  edits rejected only for the moment, right later once other edits
  land. Remembering only edits that broke a passed task keeps nearly
  everything (90%, 96%) and is the cheapest memory (88% of the
  tokens).
- Forgetting once an edit is kept answers exactly what remembering
  nothing answers, with one learner and with 4 leaves, for 5% fewer
  tokens: while nothing changes, a learner does not propose again what
  was just refused; once something changes, it may.
- Memory saves tokens, not tasks. At equal tokens no memory answers
  more held-out tasks than Saga 6's learner given the same tokens.
- A lasting memory makes leaves stall more (52, 38 and 42 leaf rounds
  with a failure and no edit kept, against 26): a leaf with few tasks
  soon has nothing left to propose. Forgetting once an edit is kept
  does not (25).

Six claims are checked by the program (`k:t_est`) and pass.

## Limits

- Only memories of rejected edits are tried. Remembering which splits
  paid (and choosing the next split by it) or which kept edits later
  regressed is not.
- The reasons are the validator's two outcomes; a model's reflection
  could say more (or be wrong).
- Diagnoses are scripted: a memory changes only which candidate edit
  comes next, never how a diagnosis reasons.
- One corpus, 36 training and 12 held-out tasks, 8 seeds, 10 rounds;
  one held-out task is about 1 point of 96.
