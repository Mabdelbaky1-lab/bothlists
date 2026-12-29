#!/bin/bash
# Builds a copy of the engine with an invented table of 60,000 spellings and measures size and time in Chrome.   tools/big_table.sh WORK_FOLDER LISTS_FOLDER...
here="$(cd "$(dirname "$0")/.." && pwd)"; w="${1:?folder for the copy}"; shift; export PATH="$HOME/.cargo/bin:$HOME/.local/node/bin:$PATH"
mkdir -p "$w" && rsync -a --exclude target --exclude answers "$here/" "$w/" && /usr/bin/python3 -I "$here/tools/make_spellings.py" "$w/data/spellings.tsv" 60000 1 || exit 1
cd "$w" && cargo build --release --offline --lib --target wasm32-unknown-unknown 2>&1 | tail -1 && cp target/wasm32-unknown-unknown/release/lists_engine.wasm web/ || exit 1
echo "module $(wc -c < web/lists_engine.wasm) bytes, packed $(gzip -9 -c web/lists_engine.wasm | wc -c)"
node tools/chrome_time.mjs "$@"
