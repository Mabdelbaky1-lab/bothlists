#!/usr/bin/python3
"""Makes two long lists of invented people, with the right answers, for speed and for checking the 90 % rule.
   /usr/bin/python3 -I tools/make_lists.py FOLDER ROWS SEED [plain|common|narrow]
Writes a.tsv (Arabic), b.tsv (Latin) and truth.tsv. 'common': a few names are very frequent, as in real life.
'narrow': only 60 own names and 50 families, so that very many strangers fit."""
import os, random, sys
folder, n, seed, how = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), (sys.argv[4:] or ['plain'])[0]
r = random.Random(seed); here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
men, women, fam, abd = [], [], [], []
for l in open(here + '/data/names.txt', encoding='utf-8'):
    if '=' not in l or l[0] == '#': continue
    left, right = l.split('=', 1); k, *ar = left.split(); lat = right.split('~')[0].split()
    if ar and lat and lat != ['llah']: {'m': men, 'f': women, 's': fam, 'c': abd}.get(k, []).append((ar, lat))
r.shuffle(men); r.shuffle(women); r.shuffle(fam)
men = [(['محمد'], ['mohammed', 'mohamed', 'muhammad', 'mohamad'])] + men[:260] + [(['عبد ' + 'ال' + a[0], 'عبدال' + a[0]], [p + x for x in l for p in ('abdul ', 'abdul', 'abdel', 'abd al-')]) for a, l in abd[:25]]
women, fam = women[:120], fam[:300]
# families that are in no list of the engine
syl = ['با', 'خر', 'مي', 'دع', 'شن', 'قط', 'رو', 'زه', 'سل', 'جع']; sl = ['ba', 'khar', 'mi', 'daa', 'shan', 'qat', 'ru', 'zah', 'sal', 'jaa']
for _ in range(25):
    i, j = r.randrange(10), r.randrange(10); fam.append(([syl[i] + syl[j] + 'اني'], [sl[i] + sl[j] + 'ani']))
if how == 'narrow': men, women, fam = men[:45], women[:18], fam[:50]
def weights(l, common): return [1 / (i + (3 if common else 40)) ** (1.0 if common else 0.5) for i in range(len(l))]
wm, ww, wf = weights(men, how == 'common'), weights(women, how == 'common'), weights(fam, how == 'common')
pick = lambda l, w: r.choices(range(len(l)), w)[0]
towns = [('الرياض', 'Riyadh', 30), ('جدة', 'Jeddah', 20), ('مكة المكرمة', 'Makkah', 10), ('الدمام', 'Dammam', 8), ('تبوك', 'Tabuk', 4), ('أبها', 'Abha', 4), ('بريدة', 'Buraidah', 4)]
def person():
    own = ('f', pick(women, ww)) if r.random() < .3 else ('m', pick(men, wm))
    return dict(own=own, mid=[pick(men, wm) for _ in range(2)], fam=pick(fam, wf), town=r.choices(towns, [t[2] for t in towns])[0], phone='5%08d' % r.randrange(10 ** 8))
def slip(s):
    if r.random() > .04 or len(s) < 5: return s
    i = r.randrange(1, len(s) - 1); return r.choice([s[:i] + s[i + 1:], s[:i] + s[i + 1] + s[i] + s[i + 2:], s[:i] + s[i] + s[i:]])
def write(p, side):
    f = lambda e: r.choice(e[side])
    own = f((women if p['own'][0] == 'f' else men)[p['own'][1]])
    mid = [f(men[m]) for m in p['mid']]; x = r.random()
    if x < .25: mid = mid[:1]
    elif x < .29: mid = []
    fm = f(fam[p['fam']]); w = [own] + mid; art = 'ال' if side == 0 else r.choice(['Al-', 'Al ', 'El-', 'al', 'Al'])
    name = [slip(q) if side else q for q in w]; last = art + slip(fm)
    if side: name = [q.title() for q in name]; last = last if last[2] in '- ' and last[3:].islower() and r.random() < .1 else art + fm.title() if last[len(art):] == fm else last
    s = ' '.join(name + [last])
    if r.random() < .08: s = last + ('،' if side == 0 else ',') + ' ' + ' '.join(name)
    if side and r.random() < .1: s = s.upper()
    t = '' if r.random() < .1 else (p['town'] if r.random() < .85 else r.choice(towns))[side]
    ph = '' if r.random() < .6 else r.choice(['0', '966', '00966', '+966 ']) + p['phone']
    return s, t, ph
both = int(n * .7); people = [person() for _ in range(2 * n - both)]
A, B = people[:n], people[n - both:]
ia, ib = list(range(n)), list(range(n - both, 2 * n - both)); r.shuffle(ia); r.shuffle(ib)
os.makedirs(folder, exist_ok=True)
for fn, ids, side, head in (('a.tsv', ia, 0, 'الرقم\tالاسم\tالمدينة\tالجوال'), ('b.tsv', ib, 1, 'No\tName\tCity\tMobile')):
    with open(os.path.join(folder, fn), 'w', encoding='utf-8') as f:
        print(head, file=f)
        for i, p in enumerate(ids): print(i + 1, *write(people[p], side), sep='\t', file=f)
pos = {p: i + 1 for i, p in enumerate(ib)}
with open(os.path.join(folder, 'truth.tsv'), 'w') as f:
    for i, p in enumerate(ia):
        if p in pos: print(i + 1, pos[p], sep='\t', file=f)
