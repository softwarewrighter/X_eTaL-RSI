# Knowledge

A knowledge repository as columns, and the scripted solver that reads
it (Recursa).

```
"kn:" u_se< "Knowledge"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Knowledge.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, provenance |
| [`demos/`](demos/) | programs that use it |
| [`tests/`](tests/) | reg-rs baselines: the test programs, the pinned export types (`types.rgt`) and the demos (`demo-*.rgt`) |

```bash
just demo-lib Knowledge     # run its demos
just run-lib Knowledge      # run its test programs
just test-lib Knowledge     # check every baseline
```
