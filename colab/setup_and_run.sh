#!/usr/bin/env bash
set -euo pipefail

# 1-command ULTRON setup & runner for Google Colab / Linux
# Usage: bash colab/setup_and_run.sh [--test] [--port 7979] [--bind 127.0.0.1:7979] [--data-dir ./ultron_data]

PORT="${PORT:-7979}"
BIND="${ULTRON_BIND:-127.0.0.1:${PORT}}"
DATA_DIR="${ULTRON_DATA_DIR:-./ultron_data}"
RUN_TESTS=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --test) RUN_TESTS=1; shift ;;
    --port) PORT="$2"; BIND="127.0.0.1:${PORT}"; shift 2 ;;
    --bind) BIND="$2"; shift 2 ;;
    --data-dir) DATA_DIR="$2"; shift 2 ;;
    *) echo "Unknown flag: $1" >&2; exit 2 ;;
  esac
done

if ! command -v cargo >/dev/null 2>&1; then
  echo "[ULTRON] Installing Rust toolchain (zero external crates required)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  export PATH="$HOME/.cargo/bin:$PATH"
fi

echo "[ULTRON] Rust version: $(rustc --version)"
echo "[ULTRON] Building ultron-runtime (release)..."
cargo build --release -p ultron-runtime

if [[ "$RUN_TESTS" -eq 1 ]]; then
  echo "[ULTRON] Running full workspace test suite..."
  cargo test --workspace --no-fail-fast
fi

echo "[ULTRON] Starting ultron-runtime on http://${BIND} (data=${DATA_DIR})"
exec ./target/release/ultron-runtime --bind "${BIND}" --data-dir "${DATA_DIR}"
