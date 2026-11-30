#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown -p mizan-core --features web
wasm-bindgen --target web --no-typescript --out-dir dist/engine target/wasm32-unknown-unknown/release/mizan_core.wasm
