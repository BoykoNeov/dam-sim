#!/usr/bin/env bash
# Build the Rust core to WebAssembly and bundle a single-file web view.
# Requires: rustup with the wasm32-unknown-unknown target, python3.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

RUSTFLAGS="-C strip=symbols" cargo build --release --target wasm32-unknown-unknown -p dam-core
mkdir -p web/pkg dist
cp target/wasm32-unknown-unknown/release/dam_core.wasm web/pkg/dam_core.wasm
python3 scripts/bundle.py
echo "Built web/pkg/dam_core.wasm and dist/index.html (single file, wasm inlined)"
