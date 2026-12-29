#!/usr/bin/python3
"""learn.py NAMES.tsv [MORE.tsv ...] [--table spellings.tsv] [--more FOLDER]
Learns out of pairs of whole names (number, Arabic name, English name, country) which Latin spelling stands for which
Arabic word, and how common each Arabic word is. Only single words are written, never a whole name. See README.md."""
import argparse, os, re, sys
from collections import Counter, defaultdict
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sounds
from sounds import fit, plain

SURE = .27        # a word pair of one person counts if the sounds fit this well
LIKELY = .62      # ... and up to here if several people have it at the same place
SEVERAL = 3
ODD, MANY = 1.15, 5   # صودري for Chowdhury: wrong letters, but always the same ones and by many
SKIP = 1.0        # price of a word that has no partner
CLEAR = .12       # so much better must a word fit its partner than any other word of the name

BIN = {"bin", "ibn", "bint", "bn", "binti", "b", "ben", "بن", "ابن", "إبن", "بنت", "إبنة", "ابنة"}
ARTICLE = {"al", "el", "ul", "il", "aal", "ال", "آل"}
SAME = {"ad", "ar", "as", "ash", "at", "az", "an", "adh", "ath", "ed", "er", "es", "esh", "et", "ez", "en", "ur", "us", "ud", "uz", "un", "ush", "ech", "ach", "ut"}
ABD = re.compile(r"abd(?:[aeiou]{0,2}(?:l|r|s|n|z|d|sh|t|ch)?)?$")
ABU = {"abu", "abou", "abo", "aboo", "abul", "aboul", "abol", "abi", "أبو", "ابو", "أبي", "أبا", "ابي", "ابا"}
ABU_SAME = re.compile(r"ab[ou]{1,2}(r|s|sh|n|z|d|t)$")
DIN = re.compile(r"(?:[aeiou]{0,2}(?:l|d)?-?)?d(?:h)?(?:i|ee|y)ne?$")
ALLAH = re.compile(r"(?:[aeou]{0,2})l{1,2}ah?$")
TITLE = {"mr", "mrs", "dr", "sir", "sheikh", "shaikh", "shaykh", "sheikha", "prince", "princess", "king", "queen", "sultan", "emir", "general", "imam", "pasha", "bey", "bek", "effendi", "lalla", "jr", "sr", "ii", "iii", "iv", "of", "the", "and", "mawlana", "maulana", "moulay", "mulla", "mullah", "saint", "pope"}
VOWEL = "aeiouy"


class Unit:
    """One word of a name. `kind`: word, abd (Abd + stem), abu, din (stem + al-Din), allah (stem + Allah)."""
    __slots__ = ("kind", "stem", "whole", "art", "bin", "shown")
    def __init__(s, kind, stem, whole=None, art=False, bin=False, shown=""):
        s.kind, s.stem, s.whole, s.art, s.bin, s.shown = kind, stem, whole or stem, art, bin, shown


def arabic_units(text, no_article):
    text = re.sub(r"\([^)]*\)?", " ", sounds.arabic(text))
    if re.search(r"[A-Za-z]", text): return []
    w = [x for x in re.split(r"[^\u0621-\u064a]+", text) if x]
    out, i, art, bin = [], 0, False, False
    def cut(x):
        """The word without its article; إلياس and ألبير have none."""
        if x.startswith("ال") and len(x) >= 4 and x != "الله" and plain(x) not in no_article: return x[2:], True
        return x, False
    while i < len(w):
        x, nxt = w[i], w[i + 1] if i + 1 < len(w) else None
        if x in BIN and nxt: bin = True; i += 1; continue
        if x in ARTICLE and nxt: art = True; i += 1; continue
        kind, stem, step, whole = "word", None, 1, None
        if x == "عبد" and nxt:
            if nxt in ("اللاه", "الاه", "الإله", "لله") and nxt != "الإله": nxt = "الله"
            if nxt == "ال" and i + 2 < len(w): stem, step = w[i + 2], 3
            else: stem, step = cut(nxt)[0] if nxt != "الله" else nxt, 2
            kind, whole = "abd", "عبد" + ("" if stem == "الله" else "ال" if nxt.startswith("ال") else "") + stem
        elif x.startswith("عبدال") and len(x) > 6: kind, whole = "abd", x; stem = "الله" if x in ("عبدالله", "عبداللاه", "عبدالاه", "عبداله") else x[5:]
        elif x in ABU and nxt and nxt not in BIN: kind, step, whole = "abu", 2, "أبو" + nxt; stem = cut(nxt)[0]
        elif nxt == "الدين": kind, stem, step, whole = "din", cut(x)[0], 2, x + nxt
        elif x.endswith("الدين") and len(x) > 6: kind, stem, whole = "din", x[:-5], x
        elif nxt == "الله" and len(x) > 2: kind, stem, step, whole = "allah", x, 2, x + nxt
        if stem is None:
            stem, a = cut(x); art = art or a; whole = stem if len(plain(stem)) > 2 or not a else "ال" + stem
        elif kind == "abu" and nxt.startswith("ال"): pass
        out.append(Unit(kind, stem, whole, art, bin, x)); art = bin = False; i += step
    return out


def latin_words(text):
    text = re.sub(r"\([^)]*\)?", " ", text)
    if sounds.CATALOGUE.search(text): text = " ".join(x for x in text.split() if not sounds.CATALOGUE.search(x))
    text = sounds.latin(text)
    # AlMutairi, ElSayed
    text = re.sub(r"\b(Al|El|Ul)(?=[A-Z][a-z])", r"\1 ", text)
    return text


def latin_units(text):
    w = [x.lower() for x in re.findall(r"[A-Za-z]+", latin_words(text))]
    out, i, art, bin = [], 0, False, False
    def skip_article(j):
        """The place of the next word that is not an article."""
        while j + 1 < len(w) and (w[j] in ARTICLE or w[j] in SAME and w[j + 1].startswith(w[j][1:])): j += 1
        return j
    while i < len(w):
        x, nxt = w[i], w[i + 1] if i + 1 < len(w) else None
        if len(x) == 1 and x != "b" or x in ("jr", "sr", "ii", "iii", "iv"): i += 1; continue
        if x in BIN and nxt and out: bin = True; i += 1; continue
        if nxt and (x in ARTICLE or x in SAME and nxt.startswith(x[1:])): art = True; i += 1; continue
        if ABD.match(x) and nxt:
            j = skip_article(i + 1)
            stem = w[j]
            if stem in ("allah", "ullah", "llah", "lah"): stem = "allah"
            out.append(Unit("abd", stem, "".join(w[i:j + 1]), art, bin, "apart")); art = bin = False; i = j + 1; continue
        if nxt and (x in ABU or ABU_SAME.match(x) and nxt.startswith(ABU_SAME.match(x).group(1))):
            j = skip_article(i + 1)
            out.append(Unit("abu", w[j], "".join(w[i:j + 1]), art, bin, "apart")); art = bin = False; i = j + 1; continue
        j = skip_article(i + 1) if nxt else i
        if nxt and len(x) > 1 and re.fullmatch(r"(?:e|a|u)?l?d{0,2}d(?:h)?(?:i|ee|ei)ne?", w[j]): out.append(Unit("din", x, "".join(w[i:j + 1]), art, bin, "apart")); art = bin = False; i = j + 1; continue
        if nxt and len(x) > 1 and w[j] in ("allah", "ullah", "llah"): out.append(Unit("allah", x, "".join(w[i:j + 1]), art, bin, "apart")); art = bin = False; i = j + 1; continue
        out.append(Unit("word", x, x, art, bin)); art = bin = False; i += 1
    return out


def stems(a, l, after):
    """All ways to read the Latin unit `l` as a unit of the kind of `a`. `after`: the next Arabic word has an article."""
    x = l.stem
    if a.kind == "word":
        if l.kind != "word": return
        yield x, 0
        if a.art and not l.art:
            m = re.match(r"(?:al|el|il|ul)(.{2,})", x)
            if m: yield m.group(1), 0
            m = re.match(r"(?:la|le|lou|l)(.{3,})", x)
            if m and fit(a.stem, x) > SURE: yield m.group(1), .05   # Larbi العربي, Lakhdar الأخضر
            m = re.match(r"[aeiou](?=([bcdfghjklmnpqrstvwxz]h?)\1)(.{3,})", x)   # Essafi, Assaggaf, Ashshibl
            if m: yield x[1 + len(m.group(1)):], .02
            elif re.match(r"a(?:sh|ch)|e(?:ch|sh)", x) and len(x) > 5: yield x[1:], .05   # Echchihab written Echihab
        if a.bin:
            m = re.match(r"b[ei]n(.{3,})", x)
            if m: yield m.group(1), .02
        if after:
            m = re.match(r"(.{3,})(?:[uea][rlsndzt]|ush)$", x)   # Shafiqur Rahman
            if m: yield m.group(1), .04
        m = re.match(r"(.{4,})u[lrsndzt]$", x)   # Fazlul Qadir, فضل قادر
        if m and not after: yield m.group(1), .1
        if l.bin and a.stem.startswith("بن"): yield "ben" + x, .05   # بنبركة Ben Barka
        return
    if l.kind == a.kind and l.shown == "apart":
        yield x, 0
        if x.startswith(("al", "el")) and len(x) > 4: yield x[2:], .03
        return
    if l.kind != "word": return
    if a.kind == "abd" and x.startswith("abd"):
        r = x[3:]
        if a.stem == "الله":
            if re.fullmatch(r"[aeou]{0,2}l{1,3}a+h?i?", r): yield "allah", 0
            return
        v = r.lstrip(VOWEL)
        if v.startswith("l"): yield v[1:], 0
        if len(v) > 2 and v[0] == v[1]: yield v[1:], 0
        if len(v) > 4 and v[:2] == v[2:4]: yield v[2:], 0
        yield v, .06
        if r != v: yield r, .1
    elif a.kind == "abu":
        m = re.match(r"ab(?:ou|oo|u|o)(.{3,})", x)
        if m:
            yield m.group(1), 0
            if m.group(1)[0] == "l": yield m.group(1)[1:], .01
        m = re.match(r"bou?(.{3,})", x)
        if m: yield m.group(1), .1
    elif a.kind == "din":
        m = DIN.search(x)
        for k in range(2, len(x) - 2):
            if m and re.fullmatch(r"(?:[aeiou]{0,2}(?:l|d)?)?d(?:h)?(?:i|ee|y)ne?", x[k:]): yield x[:k], 0
    elif a.kind == "allah":
        for k in range(2, len(x) - 2):
            if re.fullmatch(r"[aeou]{0,2}l{1,2}ah?", x[k:]): yield x[:k], 0


def match(a, l, after=False):
    """(price, Latin stem) for one Arabic unit and one Latin unit."""
    best = (9.0, "")
    for s, extra in stems(a, l, after):
        if a.stem == "الله" and s == "allah": c = 0.0
        else: c = min(fit(a.stem, s), fit(plain(a.stem), s) + .03)
        # of two readings that fit equally well the longer one: Alami in العلمي stays Alami only if علمي does not start with a
        if c + extra < best[0] - 1e-9: best = (round(c + extra, 3), s)
    return best


def lay(A, L):
    """Lays the units side by side, in order. Gives (price, [(first Arabic, how many, first Latin, how many, price, stem)])."""
    n, m = len(A), len(L)
    D = [[(1e9, None)] * (m + 1) for _ in range(n + 1)]; D[0][0] = (0.0, None)
    def go(i, j, c, step):
        if c < D[i][j][0] - 1e-9: D[i][j] = (c, step)
    for i in range(n + 1):
        for j in range(m + 1):
            c = D[i][j][0]
            if c >= 1e9: continue
            if i < n: go(i + 1, j, c + SKIP, None if False else (1, 0, 0, ""))
            if j < m: go(i, j + 1, c + SKIP, (0, 1, 0, ""))
            if i < n and j < m:
                p, s = match(A[i], L[j], i + 1 < n and (A[i + 1].art or A[i + 1].shown.startswith("ال")))
                if p <= 1.3: go(i + 1, j + 1, c + p, (1, 1, p, s))
                # one side writes one word, the other two: بو طالب Boutaleb
                if i + 1 < n and A[i].kind == A[i + 1].kind == L[j].kind == "word":
                    x = A[i].stem + A[i + 1].stem; p = min(fit(x, L[j].stem), fit(A[i].stem + "ال" + A[i + 1].stem, L[j].stem) if A[i + 1].art else 9)
                    if p <= SURE: go(i + 2, j + 1, c + p + .15, (2, 1, p, L[j].stem))
                if j + 1 < m and A[i].kind == L[j].kind == L[j + 1].kind == "word":
                    x = L[j].stem + L[j + 1].stem; p = fit(A[i].stem, x)
                    if p <= SURE: go(i + 1, j + 2, c + p + .15, (1, 2, p, x))
    steps, i, j = [], n, m
    while i or j:
        a, l, p, s = D[i][j][1]
        i -= a; j -= l; steps.append((i, a, j, l, p, s))
    return D[n][m][0], steps[::-1]


def orders(L, comma):
    """The Latin name as it stands, and with the family name turned to the other end."""
    if comma: yield L[comma:] + L[:comma], 0.0
    yield L, .3 if comma else 0.0
    if len(L) > 1: yield L[1:] + L[:1], .35; yield L[-1:] + L[:-1], .35


def read(files):
    for f in files:
        for l in open(f, encoding="utf-8"):
            p = l.rstrip("\n").split("\t")
            if len(p) >= 3: yield p[0], p[1], p[2], p[3] if len(p) > 3 else ""


def learn(rows, debug=None):
    rows = list(rows); say = Counter(people=len(rows))
    no_article = {plain(x) for r in rows for x in re.findall(r"[\u0621-\u064a]+", sounds.arabic(r[1])) if re.match("[إأآ]ل", x)} - {"الي", "ال"}
    pair, price, abd = defaultdict(Counter), {}, Counter()
    sure, maybe, joined, first, other, shown = Counter(), Counter(), Counter(), Counter(), Counter(), defaultdict(Counter)
    lands = defaultdict(Counter)
    for q, ar, en, land in rows:
        A = arabic_units(ar, no_article)
        # how common is each word: every person counts once
        seen = set()
        for k, a in enumerate(A):
            w = plain(a.whole)
            shown[w][a.whole] += 1
            if w not in seen: (first if k == 0 else other)[w] += 1; lands[w][land] += 1; seen.add(w)
            if a.kind != "word": shown[plain(a.stem)][a.stem] += 1
        head, _, tail = latin_words(en).partition(",")
        comma = len(latin_units(head)) if tail and latin_units(tail) else 0
        L = latin_units(head) + latin_units(tail) if comma else latin_units(en)
        # one word is a stage name: the whole name of somebody, so it stays out
        if len(A) < 2 or len(L) < 2: say["names of one word, left out"] += 1; continue
        best = min(((lay(A, o)[0] + extra, k, o) for k, (o, extra) in enumerate(orders(L, comma))), key=lambda x: x[:2])
        L = best[2]; steps = lay(A, L)[1]
        good = [s for s in steps if s[1] and s[3] and s[4] <= SURE]
        full = all(s[1] and s[3] and s[4] <= LIKELY for s in steps)
        if not good: say["two really different names"] += 1; continue
        left = [sum(s[k] for s in steps if not s[k + 2 if k == 1 else 1]) for k in (1, 3)]
        what = "all words fit" if full else "one name is longer, the rest fits" if not all(left) else "own name fits, another word does not" if steps[0][1] and steps[0][3] else "own name does not fit, another word does"
        say[what] += 1
        if debug: debug(what, ar, en, steps)
        done = set()
        for i, na, j, nl, p, s in steps:
            if not na or not nl: continue
            a = A[i]
            if na == 2 or nl == 2: ka = a.stem + (A[i + 1].stem if na == 2 else ""); shown[plain(ka)][ka] += 1
            else: ka = a.stem
            typed = s if a.kind != "word" or s == "ben" + L[j].stem or nl == 2 or re.fullmatch("(?:al|el)?" + s, L[j].stem) or a.bin and L[j].stem.startswith("b") else L[j].stem
            k = (plain(ka), typed)
            if k in done: continue
            # is this place clear? Another word of the name may fit nearly as well: Ahmad Hamid, أحمد حمد
            if not full and na == nl == 1:
                rival = min([match(A[x], L[j])[0] for x in range(len(A)) if x != i and plain(A[x].stem) != plain(a.stem)] + [match(a, L[y])[0] for y in range(len(L)) if y != j and L[y].stem != L[j].stem] + [9])
                if rival < p + CLEAR: say["words left out, two places possible"] += 1; continue
            done.add(k)
            if len(s) < 2 or len(k[0]) < 2: continue
            if typed != s and typed[0] == s[0] and p <= SURE: sure[k[0], s] += 1; pair[k[0], s][ka] += 1   # Shafiqur also teaches Shafiq
            if a.stem != "الله":
                # الحق: the matcher takes the article away only if three letters stay
                if a.art and len(plain(a.stem)) == 2 and na == 1: k = ("ال" + k[0], s); ka = "ال" + a.stem; shown[k[0]][ka] += 1
                pair[k][ka] += 1
                if a.kind == "abd": abd[k] += p <= SURE; joined[plain(a.whole), L[j].whole] += p <= SURE; continue
                if p <= SURE and (na, nl) == (1, 1) and not (L[j].bin and s == "ben" + L[j].stem): sure[k] += 1
                elif p <= SURE: joined[k] += 1
                elif p <= LIKELY and full or p <= ODD: maybe[k] += 1; price[k] = p
            if a.kind != "word" and p <= SURE: joined[plain(a.whole), L[j].whole] += 1
            elif a.bin and re.match("b[ei]n", L[j].stem) and L[j].stem != s: joined["بن" + plain(a.stem), L[j].stem] += 1; shown["بن" + plain(a.stem)]["بن" + a.stem] += 1
    for k, n in maybe.items():
        if sure[k] and price[k] <= LIKELY or n >= (SEVERAL if price[k] <= LIKELY else MANY): sure[k] += n
        else: say["words left out, sound does not fit and too few people"] += 1
    return sure, abd, joined, first, other, shown, pair, lands, say


def clean(sure):
    """Takes out what is most likely another name: Latin Karim beside كرم once, while a hundred people write it كريم."""
    by_la, by_ar = defaultdict(Counter), defaultdict(Counter)
    for (a, l), n in sure.items(): by_la[l][a] += n; by_ar[a][l] += n
    out, doubt = {}, {}
    for (a, l), n in sure.items():
        top, m = by_la[l].most_common(1)[0]
        best = by_ar[a].most_common(1)[0]
        lost = top != a and n == 1 and m >= 8 and best[0] != l and best[1] >= 2 and fit(a, l) >= fit(top, l) - .005
        (doubt if lost else out)[a, l] = n
    return out, doubt


ARAB_LANDS = {"egypt", "morocco", "saudi", "jordan", "emirates", "kuwait", "qatar", "bahrain", "oman", "iraq", "syria", "lebanon", "yemen", "tunisia", "algeria", "libya", "sudan", "palestine"}
# letters that write the same foreign sound
CLASS = str.maketrans({"ش": "س", "ص": "س", "ز": "س", "ذ": "س", "ظ": "س", "ث": "ت", "ط": "ت", "ض": "د", "ق": "ك", "غ": "ك", "ج": "ك", "خ": "ك", "ح": "ه"})


def bones(a):
    """Only the consonants, letters of one foreign sound made equal."""
    a = re.sub("تش", "ش", a).translate(CLASS)
    return re.sub(r"(.)\1+", r"\1", re.sub("[اويه]", "", a))


def longs(a):
    """The long vowels in order, without those at the end."""
    return re.sub("[^اوي]", "", a[1:-1])


def variants(table, lands):
    """Which Arabic words are one name, only typed in two ways (كومار, كمار), and not two names (حامد, حميد)?
    Both must be written with the same Latin spellings nearly always. Foreign names may differ in the sounds that Arabic lacks,
    Arab names only in the last letter (ندى, ندا). An ا against a ي makes another Arab name, so such words are never put together."""
    by_la, by_ar = defaultdict(set), defaultdict(Counter)
    for (a, l), n in table.items(): by_la[l].add(a); by_ar[a][l] += n
    size = {a: sum(c.values()) for a, c in by_ar.items()}
    def foreign(a):
        c = lands.get(a, {}); return sum(c.values()) and sum(n for k, n in c.items() if k not in ARAB_LANDS) / sum(c.values()) >= .7
    head, heads = {}, set()
    pairs = sorted({tuple(sorted((a, b), key=lambda x: (-size[x], x))) for s in by_la.values() for a in s for b in s if a != b}, key=lambda p: (-size[p[0]], -size[p[1]], p))
    for a, b in pairs:
        # only with the usual form itself, never by a chain: Gul, كل, Gill
        if a in head or b in head or b in heads: continue
        both = set(by_ar[a]) & set(by_ar[b])
        if min(sum(by_ar[x][l] for l in both) / size[x] for x in (a, b)) < (.5 if foreign(a) and foreign(b) and size[b] >= SEVERAL else .7): continue
        x, y = longs(a), longs(b)
        if foreign(a) and foreign(b): same = bones(a) == bones(b) and not ({x, y} == {"ا", "ي"} or len(x) == len(y) and x != y and len(a) <= 5)
        else: same = re.sub("[اهي]$", "", a) == re.sub("[اهي]$", "", b) and a[-1] in "اهي" and b[-1] in "اهي" and "ي" not in (a[-1] + b[-1]).replace("ي", "", 0 if {a[-1], b[-1]} != {"ا", "ي"} else 1)
        if same: head[b] = a; heads.add(a)
    return head


def main():
    p = argparse.ArgumentParser(description=__doc__); p.add_argument("names", nargs="+"); p.add_argument("--table", default="spellings.tsv", help="the file for the engine"); p.add_argument("--more", metavar="FOLDER", help="also write lists to read: every Latin spelling, how common each word is, what was left out")
    o = p.parse_args()
    if o.more: os.makedirs(o.more, exist_ok=True)
    sure, abd, joined, first, other, shown, pair, lands, say = learn(read(o.names))
    table, doubt = clean(sure)
    show = lambda a: shown[a].most_common(1)[0][0] if shown[a] else a
    def write(name, lines, head=None):
        if not o.more: return
        with open(os.path.join(o.more, name), "w", encoding="utf-8") as f:
            if head: f.write("# " + "\t".join(head) + "\n")
            for l in lines: f.write("\t".join(map(str, l)) + "\n")
    order = lambda d: sorted(d.items(), key=lambda x: (x[0][0], -x[1], x[0][1]))
    write("joined.tsv", ((show(a), l, n) for (a, l), n in order(+joined)))
    write("doubtful.tsv", ((show(a), l, n) for (a, l), n in order(doubt)))
    by = defaultdict(Counter)
    for (a, l), n in table.items(): by[l][a] += n
    one = variants(table, lands)
    write("variants.tsv", sorted((show(b), show(a), sum(n for (x, _), n in table.items() if x == b)) for b, a in one.items()), ("arabic word", "the same name in its usual form", "people"))
    # the file for the engine: how many people, the pairs, the words after Abd, and two ways to type one name
    with open(o.table, "w", encoding="utf-8") as f:
        f.write(f"# {say['people']} people\n")
        lines = [(pair[a, l].most_common(1)[0][0], l, n) for (a, l), n in order(table)]
        lines += [("عبد " + pair[a, l].most_common(1)[0][0], "abd " + l, n) for (a, l), n in order(+abd)]
        lines += [("عبد الله", "abd allah", first["عبدالله"] + other["عبدالله"])]
        lines += [(show(b), "=", show(a)) for b, a in sorted(one.items())]
        for l in lines: f.write("\t".join(map(str, l)) + "\n")
    kinds, lat = Counter(), []
    for l, c in by.items():
        whole, c = c, Counter()
        for a, n in whole.items(): c[one.get(a, a)] += n
        t = sum(c.values()); (a, n), rest = c.most_common(1)[0], c.most_common()[1:]
        # "only": one Arabic word so far, but fewer than nine people; one more stranger would already be a tenth
        kind = "two" if rest and n / t < .9 else "one" if n / (t + 1) >= .9 else "only" if not rest else "two"
        kinds[kind] += 1; lat.append((l, t, kind, " ".join(f"{show(x)}:{y}" for x, y in whole.most_common())))
    write("latin.tsv", sorted(lat, key=lambda x: (-x[1], x[0])), ("latin", "people", "one, two or only", "arabic words"))
    N = say["people"]
    common = sorted(((first[a] + other[a], a) for a in set(first) | set(other)), key=lambda x: (-x[0], x[1]))
    write("common.tsv", ((show(a), n, first[a], other[a], f"{10000 * n / N:.1f}", " ".join(f"{c}:{k}" for c, k in lands[a].most_common(3))) for n, a in common if len(a) > 1), ("arabic", "people", "first word", "later word", "in 10,000 people", "countries"))
    print(f"{o.table}: {len(table)} pairs, {len({a for a, _ in table})} Arabic words, {len(by)} Latin spellings, {sum(table.values())} sightings; {sum(n == 1 for n in table.values())} pairs seen once")
    print(f"joined.tsv: {len(joined)}, doubtful.tsv: {len(doubt)}, common.tsv: {len(common)}, variants.tsv: {len(one)}; Latin spellings: {dict(kinds)}")
    for k, v in say.items(): print(f"  {k}: {v}")


if __name__ == "__main__": main()
