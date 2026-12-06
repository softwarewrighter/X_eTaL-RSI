#!/usr/bin/env bash
# Record small local models proposing tools for experiment 10 (plan
# A3: asked once, replayed deterministically). For each configuration
# (or those named) it starts llama-server with the model and loop
# count, asks for a tool before every revision (tools/propose), and
# stops the server. The recordings go to experiments/10-small-models/rec/
# (LABEL.jsonl, the whole exchange; LABEL.txt, the replay table).
#
# Needs a llama.cpp with Ouro support (ggml-org/llama.cpp PR 29823, not
# merged when this was written) and the GGUF files; LLAMA_SERVER and
# MODELS say where (default: ../../ouro-support beside this repository's
# parent). Never run by the gate: it needs the models and takes about 90
# minutes on an M1 Max.
#   scripts/record-models.sh [LABEL ...]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
support="$(cd "$root/../.." && pwd)/ouro-support"
server="${LLAMA_SERVER:-$support/ggml-org/llama.cpp/build/bin/llama-server}"
models="${MODELS:-$support/models}"
port="${PORT:-8091}"
max_tokens="${MAX_TOKENS:-4096}"
out="$root/experiments/10-small-models/rec"
[ -x "$server" ] || { echo "record-models: no llama-server at $server (LLAMA_SERVER)" >&2; exit 1; }

# label  model file  loops (- for a model that does not loop)  temperature
# (the -t06 configurations sample at 0.6, Qwen3's advice for thinking,
# seed 1: is a failure at temperature 0 the greedy decoding's?)
configs="ouro14-l1 Ouro-1.4B-Thinking-Q8_0.gguf 1 0
ouro14-l2 Ouro-1.4B-Thinking-Q8_0.gguf 2 0
ouro14-l4 Ouro-1.4B-Thinking-Q8_0.gguf 4 0
ouro26-l2 Ouro-2.6B-Thinking-Q8_0.gguf 2 0
ouro26-l4 Ouro-2.6B-Thinking-Q8_0.gguf 4 0
qwen3-17 Qwen3-1.7B-Q8_0.gguf - 0
ouro14-l2-t06 Ouro-1.4B-Thinking-Q8_0.gguf 2 0.6
ouro14-l4-t06 Ouro-1.4B-Thinking-Q8_0.gguf 4 0.6
ouro26-l2-t06 Ouro-2.6B-Thinking-Q8_0.gguf 2 0.6
ouro26-l4-t06 Ouro-2.6B-Thinking-Q8_0.gguf 4 0.6
qwen3-17-t06 Qwen3-1.7B-Q8_0.gguf - 0.6"

(cd "$root/tools/propose" && cargo build -q --release)
propose="$root/target/release/propose"
traces="$(mktemp)"
trap 'rm -f "$traces"; [ -n "${pid:-}" ] && kill "$pid" 2>/dev/null; true' EXIT
"$root/scripts/run-experiment.sh" 10 traces > "$traces"
mkdir -p "$out"

while read -r label model loops temp; do
  if [ $# -gt 0 ] && ! printf '%s\n' "$@" | grep -qx "$label"; then continue; fi
  args=(-m "$models/$model" --port "$port" -c 8192 -ngl 999 --seed 1)
  loopargs=()
  if [ "$loops" != - ]; then
    args+=(--override-kv "ouro.num_loops=int:$loops")
    loopargs=(--loops "$loops")
  fi
  log="$out/$label.server.log"
  "$server" "${args[@]}" > "$log" 2>&1 &
  pid=$!
  for _ in $(seq 1 120); do
    curl -sf "http://127.0.0.1:$port/health" >/dev/null && break
    kill -0 "$pid" 2>/dev/null || { echo "record-models: $label: server exited (see $log)" >&2; exit 1; }
    sleep 1
  done
  echo "== $label ($model, loops $loops, temperature $temp)"
  "$propose" record --traces "$traces" --label "$label" --url "http://127.0.0.1:$port" \
    ${loopargs[@]+"${loopargs[@]}"} --max-tokens "$max_tokens" --temperature "$temp" --seed 1 --out "$out"
  kill "$pid"; wait "$pid" 2>/dev/null || true; pid=
  rm -f "$log"
done <<< "$configs"
