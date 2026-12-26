#!/usr/bin/env bash
# Build the browser-preview WASM core from the real Rust Command Bus.
# Usage: scripts/build_wasm.sh [--check]
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

# Reproducible bytes across machines: strip checkout/cargo-home paths so the
# committed artifact matches CI's fresh build from any directory.
CARGO_HOME_REAL="${CARGO_HOME:-$HOME/.cargo}"
export RUSTFLAGS="--remap-path-prefix=$PWD=/repo --remap-path-prefix=$CARGO_HOME_REAL=/cargo ${RUSTFLAGS:-}"

cargo build -p pixia-commands --target wasm32-unknown-unknown --release
SRC="target/wasm32-unknown-unknown/release/pixia_commands.wasm"
DST="src/lib/wasm/pixia_core.wasm"
mkdir -p "$(dirname "$DST")"

if [[ "${1:-}" == "--check" ]]; then
  TMP="$(mktemp)"
  cp "$SRC" "$TMP"
  if ! cmp -s "$TMP" "$DST"; then
    rm -f "$TMP"
    echo "WASM core artifact is stale: run scripts/build_wasm.sh and commit $DST" >&2
    exit 1
  fi
  rm -f "$TMP"
  echo "WASM core artifact matches Rust source"
  exit 0
fi

cp "$SRC" "$DST"
echo "WASM core written: $DST ($(wc -c < "$DST") bytes)"
