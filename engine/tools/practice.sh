#!/bin/bash
# Runs the practice set and marks it.   tools/practice.sh [folder for the answers]
here="$(cd "$(dirname "$0")/.." && pwd)"; p="${PRACTICE:?set PRACTICE to the folder with the practice set}"; out="${1:-$here/target/practice}"; mkdir -p "$out"
b="$here/target/release/lists-engine"
"$b" pairs "$p/pairs.tsv" > "$out/pairs.tsv"
"$b" pairs --company "$p/companies.tsv" > "$out/companies.tsv"
"$b" lists --time "$p/lists-400/a.tsv" "$p/lists-400/b.tsv" > "$out/lists-400.tsv"
cat "$out/pairs.tsv" "$out/companies.tsv" > "$out/both.tsv"
/usr/bin/python3 -I "$p/mark.py" --kinds --wrong "$out/both.tsv"
/usr/bin/python3 -I "$p/mark.py" --list 400 --wrong "$out/lists-400.tsv"
