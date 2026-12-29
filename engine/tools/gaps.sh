#!/bin/bash
# What happens when names are missing in our list? Leaves out one known name in N, five times each.
here="$(cd "$(dirname "$0")/.." && pwd)"; p="${PRACTICE:?set PRACTICE to the folder with the practice set}"; b="$here/target/release/lists-engine"; t="$(mktemp -d)"
for n in 10 5 3 2 1; do for s in 1 2 3 4 5; do
  GAPS=$n,$s "$b" pairs "$p/pairs.tsv" > "$t/x"
  /usr/bin/python3 -I "$p/mark.py" "$t/x" | awk -v n=$n -v s=$s '/same found/{f=$3}/same missed/{m=$3}/DIFFERENT CALLED/{w=$4}/open called same/{o=$4}/questions/{q=$4}END{printf "1 name in %d left out, run %d: same found %s, missed %s, different called same %s, open called same %s, questions %s\n",n,s,f,m,w,o,q}'
done; done; rm -r "$t"
