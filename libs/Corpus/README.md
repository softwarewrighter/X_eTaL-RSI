# Corpus

A fictional firm's documents and tasks with exact answers: the domain
of the Recursa experiments.

```
"co:" u_se< "Corpus"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Corpus.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, provenance |
| [`demos/`](demos/) | programs that use it |
| [`tests/`](tests/) | reg-rs baselines: the test programs, the pinned export types (`types.rgt`) and the demos (`demo-*.rgt`) |

```bash
just demo-lib Corpus     # run its demos
just run-lib Corpus      # run its test programs
just test-lib Corpus     # check every baseline
```
