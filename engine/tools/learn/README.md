# How the table of spellings was made

`data/spellings.tsv` says what people really write: which Latin spelling stands for which Arabic word, and how many people have it. It holds single words with counts and never a whole name.

**Where the names come from.** Public figures from [Wikidata](https://www.wikidata.org) (CC0, free for everybody), fetched on 29 December 2026: 10,743 people with their name in Arabic and in English, typed by thousands of volunteers. The names themselves are not in this project. A second part of them was never learned from; it is only for the marks.

## Make it again

`NAMES.tsv` has one person per line, separated by tabs: any number, Arabic name, Latin name, country (may be missing).

```
/usr/bin/python3 -I tools/learn/learn.py NAMES.tsv --table data/spellings.tsv      7 seconds, no internet
/usr/bin/python3 -I tools/learn/learn.py NAMES.tsv --table X.tsv --more FOLDER     also lists to read (how common each word is, what was left out)
/usr/bin/python3 -I tools/learn/test_learn.py                                      15 tests with invented people
/usr/bin/python3 -I tools/learn/check.py 200 7                                     200 random lines to read, 7 = seed
```

The same names always give the same file. The people come from ten countries: Egypt 3,551, Morocco 1,854, Saudi Arabia 1,369, India 1,238, Jordan 674, Pakistan 638, the Emirates 443, Bangladesh 375, Kuwait 359, the Philippines 242. The program only needs people who have a name in Arabic and in English; the query that fetched them is not kept here.

## The file

| Line | Meaning |
|---|---|
| `# 10743 people` | how many people were read, so that the engine can say how common a name is |
| `قحطاني, gahtani, 3` | three people write قحطاني like this |
| `عبد رحمن, abd rahman, 100` | the word after Abd, kept apart: Abdelali must not teach that "ali" is عالي |
| `كمار, =, كومار` | two ways to type one name |

## How it learns

1. **Words.** Accents, vowel signs and brackets go away. Al-, el, es-, bin, ibn, bint are remembered and taken off. Abd, Abu, al-Din and Allah make one unit with their neighbour, written apart or in one piece. A name of one word is somebody's whole name, so it is not learned.
2. **Sound** (`sounds.py`). Each Arabic letter has a list of Latin letters with a price; 0 fits. Short vowels are nearly free, long ones are not: that keeps محمد from Mahmoud and حسن from Hussein.
3. **Side by side.** The cheapest way to lay one name beside the other is searched, also with the family name turned to the other end. Words without a partner cost 1.
4. **What counts.** A price up to 0.27 counts for one person. Up to 0.62 it needs 3 people and a name in which everything else fits, up to 1.15 it needs 5 people (صودري for Chowdhury). If two places in a name fit nearly as well, the word is left out.
5. **As typed.** The engine only takes al- and el- away. So Larbi, Essafi and Shafiqur stay in the table as they were typed.
6. **Two ways to type one name.** Only if both share most Latin spellings and differ in sounds that Arabic lacks, or in the last letter (ندى, ندا). An ا against a ي is always another name (حامد, حميد).

## How good it is (measured on 29 December 2026)

- 8,130 pairs, 5,895 Arabic words, 7,824 Latin spellings. 5,910 pairs were seen only once.
- Two random samples of 200 lines were read. One line looked wrong, and it stands like this in the source. Most lines were judged by their sound alone, so a rare name that only looks right can still hide.
- Learned from one half of the people, the table knows 63 % of the word pairs in the other half. More names would help more than more rules.

## Limits

- A third of the people come from Egypt, 17 % from Morocco, 13 % from Saudi Arabia. The counts say how common a name is among these public figures, not in a company in Riyadh.
- Mistakes in the source stay in if they sound right.
- Translated names (يوسف and Joseph) are not learned.

AI tools helped in the process.
