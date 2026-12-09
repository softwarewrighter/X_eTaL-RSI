# SIM (self-improving memory)

Yu, Xia, Pan et al. (Google), "Self-Improvement Memory Enables
Continual Recursive Self-Improvement"
([arXiv 2611.18856](https://arxiv.org/abs/2611.18856)).

## The paper

A harness optimizer keeps a record of its own edits, each filed under
the recurring problem it addressed, with what it was predicted to fix
before evaluation and what it did fix after. The record is never
pruned, is read whole every round, and is carried when the benchmark
or the model changes. Continuing with the record beat carrying the
harness alone by 2.36 points on coding (9 of 10 paired runs), and by
3.60 to 11.33 points when the model changed. The paper warns that an
entry judged in one setting can mislead in another (retained harm).

## Here

SIM extends Exo's optimizer, so it uses Exo's libraries and adds one,
[Memory](../../libs/Memory/docs/README.md): the record as seven Int
columns. [Experiment 11](../../experiments/11-self-improving-memory/README.md)
(done, live) runs the paper's arms on the Workshop world: the record
pays on recurring work, mostly in reviews; an entry's context cuts
both ways; and reading the record has a price the paper does not
report.

What is not reproduced: the problem is a number computed from the
journal, not a diagnosis a model writes, so matching a diagnosis to
an entry is exact here. A model-written variant would use the
recording harness of experiment 10 (`tools/propose`).
