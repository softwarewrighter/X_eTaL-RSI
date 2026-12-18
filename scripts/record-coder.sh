#!/usr/bin/env bash
# Record a small local model writing X_eTaL for experiment 28 (plan A3:
# asked once, replayed deterministically): it starts llama-server with
# the model, runs tools/coder (training with lessons, then the held-out
# tasks without and with them, each program run by the pinned X_eTaL),
# and stops the server. The recording goes to
# experiments/28-xetal-coding/rec/ (LABEL.jsonl, every exchange;
# LABEL.txt, the replay table).
#
# Needs llama.cpp's llama-server and the GGUF files, as
# scripts/record-models.sh (LLAMA_SERVER, MODELS). Never run by the
# gate: it needs the model and takes an hour or two on an M1 Max.
#   scripts/record-coder.sh [LABEL]      (qwen3-17 by default)
# A label MODEL-checked records the checked lessons (coder record --mode
# checked), MODEL-compiled the held-out tasks with the rules for the
# errors of MODEL's training (--mode compiled, from rec/MODEL.jsonl).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
support="$(cd "$root/../.." && pwd)/ouro-support"
server="${LLAMA_SERVER:-$support/ggml-org/llama.cpp/build/bin/llama-server}"
models="${MODELS:-$support/models}"
port="${PORT:-8092}"
exp="$root/experiments/28-xetal-coding"
[ -x "$server" ] || { echo "record-coder: no llama-server at $server (LLAMA_SERVER)" >&2; exit 1; }
label="${1:-qwen3-17}"
base="${label%-checked}"
base="${base%-compiled}"
case "$label" in
  *-checked) mode=(--mode checked) ;;
  *-compiled) mode=(--mode compiled --rules "$exp/rules.txt" --from "$exp/rec/$base.jsonl") ;;
  *) mode=() ;;
esac
case "$base" in
  qwen3-17) model=Qwen3-1.7B-Q8_0.gguf; extra=() ;;
  ouro26-l4) model=Ouro-2.6B-Thinking-Q8_0.gguf; extra=(--override-kv "ouro.num_loops=int:4") ;;
  *) echo "record-coder: unknown label $label" >&2; exit 2 ;;
esac
(cd "$root/tools/coder" && cargo build -q --release)
mkdir -p "$exp/rec"
log="$exp/rec/$label.server.log"
"$server" -m "$models/$model" --port "$port" -c 32768 -ngl 999 --seed 1 ${extra[@]+"${extra[@]}"} > "$log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null; true' EXIT
for _ in $(seq 1 120); do
  curl -sf "http://127.0.0.1:$port/health" >/dev/null && break
  kill -0 "$pid" 2>/dev/null || { echo "record-coder: server exited (see $log)" >&2; exit 1; }
  sleep 1
done
cd "$root"
"$root/target/release/coder" record --tasks "$exp/tasks.txt" --primer "$exp/primer.txt" \
  --label "$label" --out "$exp/rec" --url "http://127.0.0.1:$port" ${mode[@]+"${mode[@]}"}
rm -f "$log"
