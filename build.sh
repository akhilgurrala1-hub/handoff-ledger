#!/bin/sh
set -eu
cargo build --locked --release -p ledger-wasm --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/ledger_wasm.wasm --target web --out-dir web/pkg --no-typescript
node --check web/app.mjs
test -s web/index.html && test -s web/style.css
