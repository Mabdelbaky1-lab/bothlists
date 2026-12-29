#!/usr/bin/python3
"""Tests with invented people.   python3 -I test_learn.py"""
import os, sys, tempfile, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import learn
from sounds import fit


def table(*names):
    rows = [(f"T{i}", a, l, land[0] if land else "egypt") for i, (a, l, *land) in enumerate(names)]
    sure, abd, joined, first, other, shown, pair, lands, say = learn.learn(rows)
    return dict(sure), +abd, +joined, first, other, lands


class Sounds(unittest.TestCase):
    def test_same(self):
        for a, l in (("محمد", "mohammed"), ("محمود", "mahmoud"), ("حسين", "hocine"), ("يسري", "yousry"), ("يوسف", "yusuf"), ("إدريس", "driss"), ("قحطاني", "gahtani"), ("كومار", "kumar"), ("تشاترجي", "chatterjee")):
            self.assertLessEqual(fit(a, l), learn.SURE, (a, l))
    def test_other(self):
        for a, l in (("محمد", "mahmoud"), ("محمود", "mohamed"), ("حسن", "hussein"), ("حسين", "hassan"), ("سالم", "saleh"), ("سمر", "samira"), ("كريم", "karam"), ("فراس", "fares"), ("حامد", "hameed"), ("أحمد", "hamad"), ("حمد", "ahmed"), ("شيخة", "sheikh"), ("سعد", "said")):
            self.assertGreater(fit(a, l), learn.SURE, (a, l))


class Names(unittest.TestCase):
    def test_article(self):
        s = table(("سامي الزنبقي", "Sami Al-Zanbaqi"), ("هاني الزنبقي", "Hani Elzanbaky"))[0]
        self.assertEqual({k for k in s if k[0] == "زنبقي"}, {("زنبقي", "zanbaqi"), ("زنبقي", "zanbaky")})
    def test_article_of_morocco(self):
        s = table(("سامي العربي", "Sami Larbi"), ("هاني الصافي", "Hani Essafi"))[0]
        self.assertIn(("عربي", "larbi"), s); self.assertIn(("صافي", "essafi"), s)
    def test_abd(self):
        for l in ("Abd al-Rahman", "Abdul Rahman", "Abdulrahman", "Abdur Rahman", "Abdurrahman", "Abd ElRahman", "ʻAbd al-Raḥmān"):
            s, abd, joined, *_ = table((f"سامي عبد الرحمن زنبقة", f"Sami {l} Zanbaqa"))
            self.assertEqual(dict(abd), {("رحمن", "rahman"): 1}, l); self.assertNotIn(("رحمن", "rahman"), s)
    def test_islam_and_din(self):
        s = table(("شفيق الإسلام زنبق", "Shafiqul Islam Zanbaq"), ("نور الدين زنبق", "Nureddine Zanbaq"))[0]
        for k in (("شفيق", "shafiqul"), ("شفيق", "shafiq"), ("اسلام", "islam"), ("نور", "nur")): self.assertIn(k, s)
    def test_bin(self):
        s = table(("سامي بن هاني الزنبق", "Sami bin Hani Al Zanbaq"), ("هاني بن زنبق", "Hani Benzanbaq"))[0]
        self.assertEqual(s["زنبق", "zanbaq"], 2)
    def test_turned(self):
        s = table(("سامي بن هاني الزنبق", "Zanbaq, Sāmī ibn Hānī"), ("ماجد هلال", "Hilal Majed"))[0]
        for k in (("زنبق", "zanbaq"), ("سامي", "sami"), ("ماجد", "majed"), ("هلال", "hilal")): self.assertIn(k, s)
    def test_longer(self):
        s = table(("سامي هاني ماجد الزنبق", "Sami Zanbaq"))[0]
        self.assertEqual(set(s), {("سامي", "sami"), ("زنبق", "zanbaq")})
    def test_other_name(self):
        s = table(("سامي الزنبق", "Sami Darwish"), ("هاني كوكب", "Peter Miller"))[0]
        self.assertEqual(set(s), {("سامي", "sami")})
    def test_one_word_is_a_whole_name(self):
        self.assertEqual(table(("زنبق", "Zanbaq"))[0], {})
    def test_people_count_once(self):
        *_, first, other, lands = table(("سامي سامي هاني", "Sami Sami Hani"), ("هاني سامي", "Hani Sami"))
        self.assertEqual((first["سامي"], other["سامي"], first["هاني"], other["هاني"]), (1, 1, 1, 1))


class Table(unittest.TestCase):
    def test_variants(self):
        t = {("كومار", "kumar"): 20, ("كمار", "kumar"): 3, ("حامد", "hamid"): 9, ("حميد", "hamid"): 9, ("مالك", "malik"): 9, ("ملك", "malik"): 4, ("ندي", "nada"): 9, ("ندا", "nada"): 3}
        lands = {a: {"india" if "ار" in a else "egypt": 9} for a, _ in t}
        self.assertEqual(learn.variants(t, lands), {"كمار": "كومار", "ندا": "ندي"})
    def test_stranger_goes(self):
        good, doubt = learn.clean({("كريم", "karim"): 30, ("كرم", "karim"): 1, ("كرم", "karam"): 9})
        self.assertEqual(set(doubt), {("كرم", "karim")})
    def test_files_hold_single_words(self):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "n.tsv"); open(f, "w", encoding="utf-8").write("T1\tسامي بن هاني الزنبق\tSami bin Hani Al-Zanbaq\tegypt\n")
            keep, sys.argv, out = sys.argv, ["learn.py", f, "--table", os.path.join(d, "spellings.tsv")], sys.stdout
            try:
                sys.stdout = open(os.devnull, "w"); learn.main()
            finally: sys.stdout.close(); sys.argv, sys.stdout = keep, out
            L = open(os.path.join(d, "spellings.tsv"), encoding="utf-8").read().splitlines()
            self.assertEqual(L[0], "# 1 people"); L = [l for l in L[1:] if not l.startswith("عبد ")]
            self.assertEqual(len(L), 3)
            for l in L:
                a, b, n = l.split("\t"); self.assertRegex(a, "^[\u0621-\u064a]+$"); self.assertRegex(b, "^[a-z]+$"); self.assertEqual(n, "1")


if __name__ == "__main__": unittest.main()
