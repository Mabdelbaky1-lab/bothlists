#!/usr/bin/python3
"""check.py [HOW_MANY] [SEED] [TABLE]: random lines of the table with their sound price, to be read by a person."""
import os, random, sys
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
from sounds import fit
n, seed = int((sys.argv + ["200"])[1]), int((sys.argv + ["", "1"])[2] if len(sys.argv) > 2 else 1)
L = [l.rstrip("\n").split("\t") for l in open(sys.argv[3] if len(sys.argv) > 3 else os.path.join(here, "../../data/spellings.tsv"), encoding="utf-8") if l[0] != "#" and "=" not in l]
for i, (a, l, k) in enumerate(random.Random(seed).sample(L, min(n, len(L))), 1): print(f"{i}\t{a}\t{l}\t{k}\t{fit(a, l)}")
