#!/usr/bin/python3
"""judge.py FOLDER answers.tsv : compares an answer for lists with truth.tsv"""
import sys
t = {tuple(l.split()) for l in open(sys.argv[1] + '/truth.tsv')}
R = [l.split('\t')[:4] for l in open(sys.argv[2], encoding='utf-8')]
same = {(a, b) for a, b, d, _ in R if d == 'same'}; ask = {(a, b) for a, b, d, _ in R if d == 'ask'}
print(f'{len(t)} true pairs: same right {len(same & t)}, SAME WRONG {len(same - t)}, right one in a question {len(ask & t)}, missed {len(t - same - ask)}; rows with a question {len({a for a, _ in ask})}, proposals {len(ask)}')
for lo, hi in ((.02, .1), (.1, .3), (.3, .5), (.5, .7), (.7, .9), (.9, .95), (.95, .99), (.99, 2)):
    v = [(a, b) in t for a, b, d, p in R if lo <= float(p) < hi]
    if v: print(f'  p {lo:.2f} to {min(hi,1):.2f}: {len(v):5d} pairs, {100 * sum(v) / len(v):5.1f} % right')
