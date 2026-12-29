"""Letters and sounds: one common form for both alphabets, and how badly an Arabic word fits a Latin one.
0 = every letter has its sound, 1 = about one real letter too many, missing or wrong."""
import re, unicodedata
from functools import lru_cache

# vowel signs, tatweel, direction marks
MARKS = re.compile("[\u0610-\u061a\u064b-\u065f\u0670\u0640\u06d6-\u06ed\u200b-\u200f\u202a-\u202e\u2060-\u2069\ufeff]")
PERSIAN = str.maketrans({"ٱ": "ا", "ی": "ي", "ې": "ي", "ے": "ي", "ک": "ك", "گ": "ك", "پ": "ب", "چ": "ج", "ڤ": "ف", "ژ": "ز", "ہ": "ه", "ھ": "ه", "ۀ": "ه", "ە": "ه"})
PLAIN = str.maketrans({"أ": "ا", "إ": "ا", "آ": "ا", "ى": "ي", "ئ": "ي", "ؤ": "و", "ة": "ه"})
# signs that only library catalogues use: nobody types these words like that
CATALOGUE = re.compile("[šḫǧḏẗṯġżḵẖŠḪǦḎṮĠŻḴ\u0331\u0332]")
QUOTES = re.compile("[\u02b0-\u02c5'’‘`´\"“”]")


def arabic(s):
    """Arabic text as typed, only without signs and with Arabic instead of Persian letters."""
    return MARKS.sub("", unicodedata.normalize("NFKC", s)).translate(PERSIAN)


def plain(w):
    """The common form for comparing: the same as in the matcher (text.rs)."""
    return w.translate(PLAIN).replace("ء", "")


def latin(s):
    """Latin letters without accents and apostrophes; the case stays."""
    s = QUOTES.sub("", s).replace("ı", "i").replace("ø", "o").replace("Ø", "O").replace("ß", "ss").replace("æ", "ae").replace("đ", "d").replace("ł", "l")
    return "".join(c for c in unicodedata.normalize("NFKD", s) if not unicodedata.combining(c))


def t(s):
    """'a:0 e:.1' -> {'a': 0.0, 'e': 0.1}; without a price the letters cost nothing."""
    return {k: float(v or 0) for k, _, v in (x.partition(":") for x in s.split())}


# What an Arabic letter (or two) can be in Latin letters. Doubled consonants are made single before.
FIT = {
    "ا": t("a aa ae:.1 ah:.15 e:.3 ea:.2 au:.25 aw:.3 o:.35 u:.35 ei:.35 i:.55"),
    "آ": t("a aa ae:.1 e:.3 o:.35 aya:.1"),
    "ى": t("a ah aa i y e:.1 ee ei:.1 ie:.1 ai:.1 ay:.1"),
    "ي": t("i y ee ie ei ai ay ey ii iy yi iyi:.05 eyi:.05 ayi:.05 e:.12 ea:.2 ae:.12 j:.4 ye:.05"),
    "و": t("w u o ou oo ow uw au aw eu:.1 ew:.1 v:.1 oe:.1 uo:.1 owo:.1 ouw wu wo we:.05 eo:.1 oa:.2 uu ue:.1 ui:.2"),
    "ع": t("a aa e i:.3 ae ea oa:.1 o:.15 u:.35 ou:.35 oo:.35 ee:.3 ai:.3 ei:.3"),
    "ء": t("a:.05 e:.05 i:.05"),
    "أ": t("a e:.03 aa ae:.1 i:.2 o:.1 u:.1 ou:.1 oo:.15 au:.1 ai:.3 ea:.1"),
    "إ": t("i e a:.15 ee:.1 y:.1 ai:.3 ei:.1 ea:.15"),
    "ئ": t("i e y ee:.1 a:.1 ai:.1 ie ei"),
    "ؤ": t("o u ou w oo a:.15 e:.2"),
    "ة": t("a ah eh ath:.2 at:.15 et:.15 e:.05 t:.2 aa:.1 ha:.1 he:.1"),
    "ه": t("h"),
    "ب": t("b p v:.2 bh:.05 ph:.2"), "ت": t("t th:.1 d:.4"), "ث": t("th t:.12 s:.12"),
    "ج": t("j g:.03 dj dg:.1 dh:.35 gu:.1 gh:.15 zh:.15 ch:.3 jh:.05 z:.4 gi:.05 ge:.05 dz:.12"),
    "ح": t("h ha:.15 kh:.35 ch:.45"), "خ": t("kh k:.2 h:.3 ch:.15 x:.2 q:.35 j:.2"),
    "د": t("d dh:.1 th:.4 t:.4"), "ذ": t("dh th:.05 d:.08 z:.08 j:.2"), "ر": t("r rh:.05"), "ز": t("z s:.15 j:.35 c:.3 zh:.1"),
    "س": t("s c:.05 z:.2 sc:.1 sh:.4 x:.4 th:.3"), "ش": t("sh ch s:.25 sch sc:.2 sz:.2 c:.3 x:.25"), "ص": t("s c:.05 z:.3"),
    "ض": t("d dh z:.12 th:.25"), "ط": t("t th:.12 d:.3"), "ظ": t("z dh th:.05 d:.08 j:.2"), "غ": t("gh g rh:.05 gu:.05 j:.3 q:.25 r:.3 k:.3 gue:.05"),
    "ف": t("f ph v pf:.1 w:.3"), "ق": t("q k c:.08 g:.04 gu:.1 qu:.05 que:.05 ck:.05 cq:.05 gh:.12 kh:.25 ck:.05"),
    "ك": t("k c ck q:.1 qu:.03 que:.05 kh:.12 ch:.15 g:.12 gu:.15 gh:.2 cqu:.05"), "ل": t("l lh:.1"), "م": t("m n:.4"), "ن": t("n m:.35 gn:.1 nh:.1"),
    # two letters together
    "تش": t("ch tch cz:.1 c:.1 tsch chh:.05"), "كس": t("x"), "دج": t("dj j g:.05"), "وا": t("oua ua:.05 oi:.05"), "وي": t("oui wi ui:.05 oy oi ooy uy"), "يو": t("u:.1 ew:.1 ue:.1 iou"),
    "أو": t("o u ou au aw oo"), "او": t("o:.05 u:.05 ou:.05 au aw ao ow ou:.05"), "إي": t("i ee ei ai ea ey y e:.05"), "اي": t("i:.05 ai ay ei ey y:.05 aye igh:.1"), "أي": t("ai ay ei i:.05 ey"),
    "تس": t("ts tz z:.1"), "تز": t("tz z:.1"), "نغ": t("ng"), "نج": t("ng"), "ئي": t("i ee y ei ai"), "يي": t("i y ee ei"), "وو": t("ou oo w u"), "اا": t("a aa"), "عا": t("a aa"), "عي": t("i ei ai ee ie ay ey"), "عو": t("ou o oo u ow aou"), "يا": t("ia ya ea:.1 ja:.3"),
}
START = {"با": t("ba baa be:.1"), "ا": t("a e i:.05 o:.05 u:.05 ou:.05 aa ae ea oo:.1 au:.1 y:.15"), "ع": t("a aa e i o u ou ae ea oa ee:.1 oo:.1 y:.1")}
END = {"ه": t("h a ah eh e:.05 ha:.05 he:.05 o:.05 ou:.05 oh:.05 u:.05 oo:.1"), "ا": t("a ah aa e:.12 ia:.4 eh:.15"), "ي": t("i y ee ie ei ai ay ey ii iy iyi yi e:.08 a:.4 eh:.3 ye")}
# an Arabic letter that nobody wrote in Latin
LOST = {"ع": .02, "ء": .02, "أ": .15, "ئ": .1, "ؤ": .15, "ا": .45, "آ": .5, "ى": .45, "ي": .5, "و": .6, "ه": .5, "ة": .5, "ح": .55, "ق": .7}
# Latin vowels that Arabic does not write (short ones); long ones speak for another name
SHORT = {"a": .02, "e": .02, "i": .03, "o": .03, "u": .03, "y": .1, "ou": .08, "oo": .2, "aa": .15, "ee": .4, "ai": .45, "ei": .45, "ay": .45, "ie": .3, "ea": .15, "ue": .15, "ia": .5, "io": .5, "eu": .15}

# short forms that are always this name
SHORTENED = {"محمد": {"md", "mohd", "muhd", "mohmd", "mhd", "mohd"}}


@lru_cache(maxsize=None)
def fit(ar, la):
    """How badly the Arabic word `ar` fits the Latin word `la`."""
    if la in SHORTENED.get(ar, ()): return .1
    la = re.sub(r"([bcdfghjklmnpqrstvwxyz])\1+", r"\1", la)
    n, m = len(ar), len(la)
    if not n or not m or n > 24 or m > 30: return 9.0
    D = [[9.0] * (m + 1) for _ in range(n + 1)]; D[0][0] = 0.0
    # Brahim, Driss, Mhamed: Morocco drops the first vowel and starts with two consonants
    cluster = m > 2 and not set(la[:2]) & set("aeiouy") and la[:2] not in ("kh", "gh", "sh", "ch", "th", "dh", "ph", "rh")
    ends = max((j for j, c in enumerate(la) if c in "aeiouy"), default=-1) if la[-1] not in "aeiouy" else m - 3 if m > 4 and la[-2] not in "aeiouy" and la[-3] in "aeiouy" else -1
    for i in range(n + 1):
        for j in range(m + 1):
            d = D[i][j]
            if d > 2.5: continue
            def go(a, b, c):
                if d + c < D[a][b]: D[a][b] = d + c
            # a Latin letter alone
            for k in (1, 2):
                if j + k > m: break
                x = la[j:j + k]
                if x in SHORT:
                    c = SHORT[x]
                    if j + k == m and j: c = {"e": .05, "y": .55, "i": .55, "ie": .55, "ee": .6}.get(x, .5)
                    elif j == 0: c = .4
                    # Mahmoud is not محمد: a dark vowel in the last syllable is usually a long one; Yousry and Yunus are fine
                    # two vowels one after the other are a long one: Hussain is not حسن, Hameed is not حامد
                    elif k == 1 and la[j - 1] in "aeiou": c = .4 if x in "iyu" or x == la[j - 1] == "e" else .2 if x == la[j - 1] else .08
                    elif x in ("ou", "oo", "u") and j <= ends < j + k and (before := set(la[:j]) & set("aeiou")): c = .12 if before <= {"u", "o"} else .5 if k == 2 else .27 if la[-1] not in "aeiouy" else .1
                    go(i, j + k, c)
                elif k == 1: go(i, j + 1, .12 if x == "h" and j + 1 == m else .4 if x == "h" else .35 if j + 1 == m and x in "tsx" else 1.0)
            if i == n: continue
            # an Arabic letter alone
            c = LOST.get(ar[i], 1.0)
            if i and i + 1 == n and ar[i] == "و": c = .3  # عمرو Amr
            if i == 0 and ar[i] in "اأإ": c = .08 if n > 1 and ar[1] in "وي" else .45
            if i and ar[i] == ar[i - 1]: c = min(c, .1)  # دوللي Dolly
            if i == 0 and ar[i] in "اأإ" and cluster: c = .1
            go(i + 1, j, c)
            # both together
            for k in (1, 2):
                if i + k > n: break
                g = ar[i:i + k]
                f = START.get(g) if i == 0 else END.get(g) if i + k == n else None
                f = f or FIT.get(g)
                if not f: continue
                for x, c in f.items():
                    if g in ("ة", "ه") and i + k == n and x == "h" and j and la[j - 1] not in "aeiouy": c = 1.0  # Sheikh is not شيخة
                    if la.startswith(x, j): go(i + k, j + len(x), c)
    return round(D[n][m], 3)
