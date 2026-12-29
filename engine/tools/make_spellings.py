#!/usr/bin/python3
"""make_spellings.py OUT.tsv LINES SEED : invents a large table of spellings, only to measure time and size.
Known names get more spellings, the rest are invented words. The counts mean nothing."""
import os, random, sys
out, lines, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
R = random.Random(seed); here = os.path.dirname(os.path.abspath(__file__))
L = {'ا': ['a', 'a', 'aa', 'e'], 'أ': ['a', 'e'], 'إ': ['i', 'e'], 'آ': ['a', 'aa'], 'ب': ['b'], 'ت': ['t'], 'ث': ['th', 't'], 'ج': ['j', 'j', 'g', 'dj'], 'ح': ['h'], 'خ': ['kh', 'kh', 'k'], 'د': ['d'], 'ذ': ['dh', 'th', 'z'],
     'ر': ['r'], 'ز': ['z'], 'س': ['s', 's', 'ss'], 'ش': ['sh', 'sh', 'ch'], 'ص': ['s'], 'ض': ['d', 'dh'], 'ط': ['t'], 'ظ': ['z', 'dh', 'th'], 'ع': ['a', 'a', 'e', ''], 'غ': ['gh', 'g'], 'ف': ['f'], 'ق': ['q', 'q', 'k', 'g'],
     'ك': ['k'], 'ل': ['l'], 'م': ['m'], 'ن': ['n'], 'ه': ['h'], 'ة': ['a', 'ah', 'eh'], 'و': ['w', 'ou', 'oo', 'u'], 'ي': ['i', 'y', 'ee'], 'ى': ['a'], 'ئ': ['e', 'i'], 'ؤ': ['o'], 'ء': ['', 'a']}
def spell(w):
    s = ''
    for i, c in enumerate(w):
        x = R.choice(L.get(c, ['']))
        if s and x and s[-1] not in 'aeiou' and x[0] not in 'aeiou': s += R.choice(['a', 'a', 'e', 'i', 'o', 'u', ''])
        s += x
    return s
words = []
for l in open(os.path.join(here, '..', 'data', 'names.txt'), encoding='utf-8'):
    if l[0] in 'mfs' and '=' in l: words.append(l.split('=')[0].split()[1])
base = 'ابتثجحخدذرزسشصضطظعغفقكلمنهوي'
seen, n = set(words), 0
while len(words) < lines // 5:
    w = ''.join(R.choice(base) for _ in range(R.choice([3, 4, 4, 5, 5, 6]))) + R.choice(['', '', '', 'ة', 'ي', 'ان'])
    if w not in seen: seen.add(w); words.append(w)
rows = set()
while len(rows) < lines:
    w = words[min(len(words) - 1, int(R.expovariate(1.6) * len(words) / 3))]; s = spell(w)
    if len(s) > 2: rows.add((w, s))
with open(out, 'w', encoding='utf-8') as f:
    for w, s in sorted(rows): f.write(f'{w}\t{s}\t{max(1, int(R.paretovariate(0.8)))}\n')
