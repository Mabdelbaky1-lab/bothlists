#!/bin/bash
# Makes five pairs of invented lists with known answers and judges the engine.   tools/own_lists.sh FOLDER
here="$(cd "$(dirname "$0")/.." && pwd)"; S="$1"
while read -r how n seed; do
  d="$S/$how$n-$seed"; [ -f "$d/truth.tsv" ] || /usr/bin/python3 -I "$here/tools/make_lists.py" "$d" "$n" "$seed" "$how"
  echo "== $how, $n rows, seed $seed"
  "$here/target/release/lists-engine" lists --time "$d/a.tsv" "$d/b.tsv" > "$d/out.tsv"
  /usr/bin/python3 -I "$here/tools/judge.py" "$d" "$d/out.tsv"
done <<'L'
narrow 10000 3
narrow 2000 5
common 10000 8
common 150 9
plain 10000 6
L
