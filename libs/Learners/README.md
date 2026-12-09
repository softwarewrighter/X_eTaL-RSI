# Learners

The learning procedures over a Knowledge repository: solve, diagnose, edit, validate, round after round.

```
"le:" u_se< "Learners"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Learners.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, provenance |
| [`demos/`](demos/) | programs that use it |
| [`tests/`](tests/) | reg-rs baselines: the test programs, the pinned export types (`types.rgt`) and the demos (`demo-*.rgt`) |

```bash
just demo-lib Learners     # run its demos
just run-lib Learners      # run its test programs
just test-lib Learners     # check every baseline
```
