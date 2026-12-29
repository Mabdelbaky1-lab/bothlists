#!/bin/bash
# Builds the matcher and the page, then runs every test side by side. Loads nothing from the internet.
#   ./check.sh                    everything (on a Mac also in Safari's engine)
#   ./check.sh engine | page | browser
# Needs Rust with the target wasm32-unknown-unknown, Node 22.13 or newer, Python 3 and Chrome. Another browser: BROWSER=firefox ./check.sh, none: BROWSER=none
set -euo pipefail
cd "$(dirname "$0")"; export PATH="$PATH:$HOME/.cargo/bin:$HOME/.local/node/bin"
command -v cargo >/dev/null || { echo "Rust is missing (cargo). See https://rustup.rs"; exit 1; }
command -v node >/dev/null || { echo "Node is missing. See https://nodejs.org"; exit 1; }
log=$(mktemp); trap 'rm -f "$log"' EXIT
engine/build.sh >"$log" 2>&1 || { cat "$log"; exit 1; }
node page/build.mjs 2>"$log" || { cat "$log"; exit 1; }
node page/test/all.mjs "$@"
