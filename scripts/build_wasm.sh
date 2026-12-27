#!/usr/bin/env bash
# Build the browser-preview WASM artifacts from the real Rust crates:
# - pixia_core.wasm: Command Bus / IR session (editor bridge)
# - pixia_runtime.wasm: compiler + deterministic simulation (runtime shell)
# - pixia_export.wasm: HTML5 packager (atlas, strip, credits, deterministic zip)
# - pixia_agent.wasm: agent planner/tool layer (typed Command Bus steps)
# - pixia_store.wasm: project migration/serialize/zip/thumbnail store
# - pixia_audio.wasm: deterministic SFX synth presets -> WAV
# Usage: scripts/build_wasm.sh [--check]
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

# Reproducible bytes across machines: strip checkout/cargo-home paths so the
# committed artifacts match CI's fresh build from any directory.
CARGO_HOME_REAL="${CARGO_HOME:-$HOME/.cargo}"
export RUSTFLAGS="--remap-path-prefix=$PWD=/repo --remap-path-prefix=$CARGO_HOME_REAL=/cargo ${RUSTFLAGS:-}"

build_one() {
  local crate="$1"
  local lib="$2"
  local dst="$3"
  cargo build -p "$crate" --target wasm32-unknown-unknown --release
  local src="target/wasm32-unknown-unknown/release/${lib}.wasm"
  mkdir -p "$(dirname "$dst")"
  local gz="${dst}.gz"
  if [[ "${CHECK:-0}" == "1" ]]; then
    local tmp tmpgz
    tmp="$(mktemp)"
    tmpgz="$(mktemp)"
    cp "$src" "$tmp"
    node -e "const fs=require('fs'),z=require('zlib');fs.writeFileSync(process.argv[2], z.gzipSync(fs.readFileSync(process.argv[1]), { level: 9 }));" "$tmp" "$tmpgz"
    if ! cmp -s "$tmp" "$dst"; then
      rm -f "$tmp" "$tmpgz"
      echo "WASM artifact is stale: run scripts/build_wasm.sh and commit $dst" >&2
      exit 1
    fi
    if ! cmp -s "$tmpgz" "$gz"; then
      rm -f "$tmp" "$tmpgz"
      echo "WASM gzip artifact is stale: run scripts/build_wasm.sh and commit $gz" >&2
      exit 1
    fi
    rm -f "$tmp" "$tmpgz"
    echo "WASM artifact matches Rust source: $dst (+ .gz)"
  else
    cp "$src" "$dst"
    node -e "const fs=require('fs'),z=require('zlib');fs.writeFileSync(process.argv[2], z.gzipSync(fs.readFileSync(process.argv[1]), { level: 9 }));" "$dst" "$gz"
    echo "WASM written: $dst ($(wc -c < "$dst") bytes; gzip $(wc -c < "$gz") bytes)"
  fi
}

if [[ "${1:-}" == "--check" ]]; then
  CHECK=1
fi
build_one pixia-commands pixia_commands src/lib/wasm/pixia_core.wasm
build_one pixia-runtime-wasm pixia_runtime_wasm src/lib/wasm/pixia_runtime.wasm
build_one pixia-export pixia_export src/lib/wasm/pixia_export.wasm
build_one pixia-agent pixia_agent src/lib/wasm/pixia_agent.wasm
build_one pixia-store pixia_store src/lib/wasm/pixia_store.wasm
build_one pixia-audio pixia_audio src/lib/wasm/pixia_audio.wasm
