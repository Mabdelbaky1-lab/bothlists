#!/bin/bash
# Builds the command and the WebAssembly module, offline and without any crate of other people.
cd "$(dirname "$0")" && export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release --offline && cargo build --release --offline --lib --target wasm32-unknown-unknown || exit 1
mkdir -p web && cp target/wasm32-unknown-unknown/release/lists_engine.wasm web/ && ls -l web/lists_engine.wasm target/release/lists-engine
