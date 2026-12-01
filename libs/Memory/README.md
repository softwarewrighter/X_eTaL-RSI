# Memory

The optimizer's record of its attempts by problem: self-improving
memory (SIM) as data.

```
"mm:" u_se< "Memory"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Memory.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, provenance |
| [`demos/`](demos/) | programs that use it |
| [`tests/`](tests/) | reg-rs baselines: the test programs, the pinned export types (`types.rgt`) and the demos (`demo-*.rgt`) |

```bash
just demo-lib Memory     # run its demos
just run-lib Memory      # run its test programs
just test-lib Memory     # check every baseline
```
