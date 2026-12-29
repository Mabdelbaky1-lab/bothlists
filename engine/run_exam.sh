#!/bin/bash
# Answers an exam folder that is built like the practice set.
#   ./run_exam.sh EXAM_FOLDER [ANSWER_FOLDER]          (answers go to ./answers if no folder is given)
#
# Reads   pairs.tsv, companies.tsv            id, first, second
#         lists-*/a.tsv and lists-*/b.tsv     two lists, headings first
#         (or a.tsv and b.tsv in the exam folder itself)
# Writes  pairs.tsv, companies.tsv            id <tab> same | ask | different
#         lists-*.tsv                         row in a <tab> row in b <tab> same | ask | unsure
#                                             (unsure: doubtful, but over the limit of 1 question for 20 rows.
#                                              mark.py does not count these lines, so they count as missed.)
#         reasons/...                         the same answers with score and reason, to read
# It never opens a key: only the names above are used.
set -u -o pipefail
here="$(cd "$(dirname "$0")" && pwd)"
[ $# -ge 1 ] && [ -d "$1" ] || { sed -n '2,3p' "$0"; exit 2; }
exam="$(cd "$1" && pwd)"; out="${2:-$here/answers}"; b="$here/target/release/lists-engine"
[ -x "$b" ] || "$here/build.sh" >&2 || exit 1
mkdir -p "$out/reasons" && out="$(cd "$out" && pwd)" || exit 1
[ "$out" != "$exam" ] || { echo "The answers need another folder than the exam." >&2; exit 2; }
done=0; bad=0
pairs() {   # file, option
  [ -f "$exam/$1.tsv" ] || return 0
  if "$b" pairs $2 "$exam/$1.tsv" > "$out/reasons/$1.tsv" && cut -f1,2 "$out/reasons/$1.tsv" > "$out/$1.tsv"; then
    done=$((done + 1)); echo "$1: $(wc -l < "$out/$1.tsv" | tr -d ' ') answers, $(awk -F'\t' '$2=="ask"' "$out/$1.tsv" | wc -l | tr -d ' ') of them questions"
  else bad=1; echo "$1: failed" >&2; fi
}
lists() {   # folder, name
  if "$b" lists --person --time "$1/a.tsv" "$1/b.tsv" > "$out/reasons/$2.tsv" && cut -f1-3 "$out/reasons/$2.tsv" > "$out/$2.tsv"; then done=$((done + 1)); echo "$2: written"; else bad=1; echo "$2: failed" >&2; fi
}
pairs pairs --person
pairs companies --company
for d in "$exam"/lists-*/; do [ -f "$d/a.tsv" ] && [ -f "$d/b.tsv" ] && lists "${d%/}" "$(basename "$d")"; done
[ -f "$exam/a.tsv" ] && [ -f "$exam/b.tsv" ] && lists "$exam" lists
[ $done -gt 0 ] || { echo "Nothing to answer in $exam" >&2; exit 2; }
echo "Answers: $out"
exit $bad
