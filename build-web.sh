#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --locked --release --target wasm32-unknown-unknown
mkdir -p dist
cp -R web/. dist/
cp target/wasm32-unknown-unknown/release/patatrak.wasm dist/
