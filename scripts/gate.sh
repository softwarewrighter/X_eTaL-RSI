#!/usr/bin/env bash
# The pre-commit gate: the pinned X_eTaL, the asks against its ledger,
# every library (baselines, doc examples) and experiment (baselines),
# the pages' shell and web apps (native tests, wasm32; just pages and
# just browser-check put them in a real browser, as just publish does),
# the recording harnesses (tools/propose; tools/coder, with every
# recorded program of experiment 28 run again by the pinned X_eTaL),
# spelling (American), ASCII-only markdown. With --fast (just check,
# before each commit) the slow experiments (scripts/slow-experiments.txt)
# are skipped; the full gate runs after each push (just push).
#   scripts/gate.sh [--fast]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
fast=""; [ "${1:-}" = --fast ] && fast=1
step() { printf '==> %s\n' "$*"; }
step "the pinned X_eTaL"
scripts/check-xetal.sh
step "the asks"
scripts/py scripts/check-asks.py --self-test
scripts/py scripts/check-asks.py
step "the libraries"
scripts/test-libs.sh
scripts/doc-test.sh
if [ -n "$fast" ]; then
  step "the experiments, but the slow ones ($(grep -v '^#' scripts/slow-experiments.txt | tr '\n' ' '))"
  scripts/test-experiments.sh $(scripts/experiments.sh fast)
else
  step "the experiments"
  scripts/test-experiments.sh
fi
step "the pages: the shared shell and each web app (native tests in release, where X_eTaL runs fast; wasm32)"
(cd shared/microscope && cargo test -q >/dev/null 2>&1 && cargo check -q --target wasm32-unknown-unknown) || { echo "FAIL: shared/microscope"; exit 1; }
for w in experiments/*/web; do
  [ -f "$w/Cargo.toml" ] || continue
  (cd "$w" && cargo test -q --release >/dev/null 2>&1 && cargo check -q --target wasm32-unknown-unknown) || { (cd "$w" && cargo test -q --release); echo "FAIL: $w"; exit 1; }
  echo "ok: $w"
done
step "the tools: tools/propose (the recording harness of experiment 10: its parser and prompt)"
(cd tools/propose && cargo test -q >/dev/null 2>&1) || { (cd tools/propose && cargo test -q); echo "FAIL: tools/propose"; exit 1; }
echo "ok: tools/propose"
step "the tools: tools/coder (experiment 28's harness: its tests, the tasks' references, the rules' examples, every recorded program and lesson check run again)"
(cd tools/coder && cargo test -q >/dev/null 2>&1 && cargo build -q --release) || { (cd tools/coder && cargo test -q); echo "FAIL: tools/coder"; exit 1; }
target/release/coder suite --tasks experiments/28-xetal-coding/tasks.txt
target/release/coder rules --rules experiments/28-xetal-coding/rules.txt
recs=(experiments/28-xetal-coding/rec/*.jsonl)
[ -e "${recs[0]}" ] && target/release/coder check --tasks experiments/28-xetal-coding/tasks.txt "${recs[@]}"
step "spelling"
scripts/py scripts/check-spelling.py --self-test
scripts/py scripts/check-spelling.py
scripts/py scripts/check-changes.py --self-test
scripts/py scripts/check-changes.py
step "markdown"
md=(README.md CHANGES.md docs/plan.md docs/xetal-asks.md docs/related.md docs/report.md shared/microscope/README.md)
for f in docs/papers/*.md tools/*/README.md libs/*/README.md libs/*/docs/README.md experiments/*/README.md; do [ -e "$f" ] && md+=("$f"); done
for f in "${md[@]}"; do sw-markdown-checker -f "$f" >/dev/null || { sw-markdown-checker -f "$f"; exit 1; }; done
echo "gate: ok${fast:+ (fast: the slow experiments not run; just gate runs them)}"
