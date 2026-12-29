# The matcher

Two lists should fit together and do not, because the names are spelled differently. This engine finds who is the same, says why in one plain sentence, and asks when it is not sure. It is written in Rust without any crate, as a small command and as a WebAssembly module (1,251 KB, 431 KB packed). It knows Arabic and Latin letters, people, companies, and lists that hold only numbers or codes.

```
$ lists-engine pair "Mohammed Abdul Rahman Al-Otaibi" "محمد عبدالرحمن العتيبي"
same   All names agree; ...
$ lists-engine pair "ناصر عمر الراوي" "Nasser Al-Rawi"
ask    The father's name (عمر) is missing in list B; too few names to be sure; ...
$ lists-engine pair --company "Blue Palm Trading Co. Ltd" "شركة النخلة الزرقاء للتجارة"
same   All names agree; Blue means الزرقاء; Palm means النخلة
$ lists-engine pair --code "INV-2207" "INV-2270"
ask    Two neighbouring digits are swapped: INV-2207 and INV-2270.
```

## Why letters alone cannot do it

The usual way is to count how many letters differ and to draw a line. For Arabic names there is no such line. With Jaro-Winkler, a common measure, محمد and محمود (two people) are 0.95 alike, but Hussein and Hocine (one name, two countries) only 0.66, and محمد and Mohammed 0.00. So the engine asks other questions, in this order.

## How two words are compared (`words.rs`, `sound.rs`)

1. **One common form.** أإآ become ا, ة becomes ه, vowel signs go away. Latin words become sounds: kh, gh, sh are one sign each, o = ou = oo, double letters are one. What the person typed is never changed.
2. **What do people really write?** `data/spellings.tsv` holds 8,130 pairs of one Arabic word and one Latin spelling, with the number of people who write it like this. It was learned from 10,743 public figures in Wikidata (CC0); [`tools/learn`](tools/learn/README.md) explains how, and holds the program. The table is asked first:
   - The spelling belongs to this Arabic word in at least 3 of 4 cases: the same name. If only one or two people were seen, the letters have to fit too.
   - Two real names share the spelling: a question. Hamid is حميد 16 times and حامد 14 times.
   - Less than 1 in 20: ignored, that is a mistake in the source.
   - Both words are known, but nobody writes the one as the other: never "same" only because the letters fit.
3. **Are both words known names?** `data/names.txt` holds about 1,800 lines, `data/foreign.txt` 1,400 more for other countries, each with the Arabic form and its usual Latin spellings. If both words are known, the list decides and not the letters: Salem and Saleh are two names, Gamal and جمال are one. If the letters fit although our list has them apart, the list may have a gap: that is asked.
4. **Is only one known?** Then the other can be a new spelling or a slip of the finger: one letter too many, missing, swapped, or its neighbour on the keyboard. A change that often makes another name (only the vowels, the first letter, an i at the end) is asked. In the own name and the family name every slip is asked, except two neighbours that changed places.
5. **Is none known?** Then an Arabic word is laid beside a Latin word, letter by letter, with a price for each pair: ق and q cost 0, ق and g 0.1, ق and m 1.2. Short vowels are nearly free, because Arabic does not write them. A long ا against e is expensive: that is the difference between فراس and Fares.

## How two people are compared (`parse.rs`, `person.rs`)

First the text becomes words: titles, ranks and "bin" go, "Al-" is remembered but not compared, Abd belongs to the next word, al-Din and Allah to the one before. Some words can be read in two ways (Lahcen = الحسن, Benomar = بن عمر, Shafiqul Islam); the second way counts only if the other list has exactly that. The family name is turned to the end only if it is marked (a comma, an article, a known family name). Then own name meets own name, father meets father, family meets family.

- **Same** needs the own name and two more names, or every name on both sides, and nothing that speaks against it.
- **Different:** another own name, father, grandfather or family. If the names only moved by one place, the reason adds that it looks like father and son.
- **Ask** is everything between: only own name and family, a single letter, the same names in another order, or a first Mohammed that only one list has.

**Cut off.** Banks cut names after 30 or 35 letters. If a name has exactly this length, or if the whole column ends at one length, the last word may be a part: "AL-OTAI" fits العتيبي, and half a grandfather's name is left out instead of being called different. A name that could also be whole is asked: Harb and Harbi are two families.

**Two name columns.** If a list has the name in both alphabets, every name is compared with every name, the better pair counts, and the reason says which columns these were. If the two columns contradict each other, the pair is asked.

## How two companies are compared (`company.rs`)

A company name has parts, and each has its own rule. LLC, Ltd and شركة are one legal form, but an establishment (مؤسسة) against a company is asked. Another business, branch or number is a different company; if it is missing on one side, that is a question. The trade name can be translated (1,200 lines in `data/business.txt`), written by sound (Al Nakhla, or ستون بريدج for Stonebridge), spelled in letters (كيو زد إف for QZF), or be the owner's name; then the rules for people's words apply. A word that we cannot translate leads to a question, never to "different": two words are proven different only if we know what both mean, or if an Arab name stands in Latin letters.

## How codes are compared (`codes.rs`)

Invoices, items, orders, staff numbers: the first column of code, number, IBAN, e-mail, phone that both lists have. Spaces, hyphens, small letters and Arabic digits change nothing. One digit swapped, wrong, missing or too many, O for 0, or zeros lost in front are asked, with a sentence that says which. So is a number without its letters (20729 for INV-020729). 2026-1-11 and 2026-11-1 are cut in other places, so they are asked too. But in a row of numbers (1001, 1002, 1003) the next number is simply the next invoice, so "one other digit" is asked there only if the amount or the date agrees. A code that stands several times goes with the row that has the same amount. If both lists hold nothing but amounts, these are compared: 5,500.00 is 5500.

## How two lists are compared (`lists.rs`)

0. **The plain case first.** The same name in the same letters in both lists, and no other column against it, needs no rule.

1. **Do not compare everything.** 10,000 by 10,000 rows are 100 million pairs. Only rows that share two words, one rare word, a phone number or an ID are looked at: 170,000 to 610,000 pairs in our tests.
2. **A common name proves less than a rare one.** The engine counts how often each word stands in the lists, looks up in the table how common it is among all people, and takes the more careful of the two. So it can estimate how many strangers would fit by chance. With all rows that fit, this gives each pair a chance p.
3. **Why 0.9?** A wrong "same" costs as much as ten questions. So the engine says "same" only if the rules agree and p is at least 0.9. On lists of real names with known answers, 130 of 132 pairs with p from 0.90 to 0.95 were right.
4. **Other columns.** The same phone, ID, staff number, IBAN or e-mail turns a question into "same", but never makes one person out of two own names: father and son share phones, so that is asked. If the account, ID or staff number of a row stands in another row of the other list, the pair is never "same". Another birth date turns "same" into a question; 12/10/1990 is read with the help of the whole column, and if that does not help it does not count. An amount never decides, but it puts the row with the same amount first and stops a "same" with another amount beside it. A number that stands in more than four rows is an office number and is ignored, and so is a day that all rows share. Another IBAN never speaks against a match: that is a difference to show, not another person. Staff numbers count only if the names behind them agree in most rows. The reason always says which column decided.
5. **One partner for each row.** If a name stands twice in one list, only another column can decide. Such doubles are reported.
6. **Few questions.** At most one question for 20 rows of the longer list (but always up to 10), the best chance first. The other doubtful rows are marked `later` (`unsure` in the command) and belong on a sheet that nobody has to answer.
7. **Memory.** Each pair has a key: a fingerprint of both names and phone numbers, the same when the lists are swapped. It is the sum of two fingerprints, so a match that was made by hand is found again even if no rule would propose it. The page keeps the person's answers under these keys and hands them back in `decided`; `used` says which of them were needed. A key says nothing about which of two namesakes was meant, so rows whose name and number stand twice in a list have an empty key and are asked again.

## Results (all measured on 29 December 2026, on an Apple M5)

**Real names.** Public figures and companies from Wikidata that the engine never learned from. "Look-alikes" are the most similar other names, really different in Arabic.

| Exam with real names | Before learning | Now |
|---|---|---|
| 2,500 people in two alphabets: found / asked / missed | 76.2 / 13.2 / 10.6 % | 83.0 / 12.2 / 4.8 % |
| 1,500 look-alikes called the same | 2 | 1 |
| Two lists of 2,000 rows, 1,400 people in both: found / in one of 100 questions / on the sheet "not sure" / missed | 67.0 / 7.0 / 9.2 / 16.8 % | 76.9 / 7.1 / 9.0 / 7.0 % |
| Wrong pairs in these lists | 3 | 0 |
| 127 companies: found / asked / missed | 31.5 / 63.8 / 4.7 % | 55.9 / 37.8 / 6.3 % |
| 60 look-alike companies called the same | 0 | 0 |

About half of the names that are still missed cannot be known from the name alone: a stage name, a title, a mistake in the source. The weakest country is Bangladesh with 15 % missed.

| Practice set with invented names | Result |
|---|---|
| 431 pairs of people | 207 of 224 same found and 17 asked, 0 of 174 different called same, 51 questions in all, 1 open pair called same |
| 169 pairs of companies | 85 of 85 same found, 0 of 68 different called same, 19 questions |
| Two lists of 400 rows | 270 of 295 pairs found, 1 wrong, 20 in one of the 20 questions, 5 not found or only on the sheet "not sure" |

**The first exam, with a key that the builder never saw:** 6 of 258 "same" were wrong in pairs full of traps, 11 of 6,155 in two lists of 10,000. The matcher was repaired after that.

**The last exam, taken once, with real names that nobody had looked at while building** (14,415 people and 493 companies from Wikidata): 6,000 people found / asked / missed 83.2 / 12.1 / 4.7 %, 18 of 4,000 look-alikes called the same. Two lists of 11,100 rows with 8,310 people in both and nothing but names: 5,857 called the same, 13 of them wrong (7 with exactly the same name), 667 neither found nor asked. Companies 60.2 / 35.9 / 3.9 %, 0 of 300 look-alikes called the same.

**Read this with care.** The rules were improved while looking at the practice set, and some also while counting on the exam with real names, so new names may give slightly lower marks. Two other tests:

- **Names that our list does not know** (`tools/gaps.sh`). We take out one known name in ten, five times: 0 to 1 of the 174 different pairs are then called same. With one in five it is 0 to 2, with one in three 0 to 1. Without the whole list, with the table of real spellings only, 181 of 224 are still found and 2 are wrong.
- **Long invented lists** (`tools/own_lists.sh`), 10,000 rows each, 7,000 people in both, 500 questions. Many names: 6,245 found, 0 wrong. Some names very common: 6,216 found, 3 wrong. Only 60 own names and 50 families: 5,895 found, 13 wrong. The names come from our own list, so real lists will be harder.

| Two lists of 10,000 rows, in Chrome 159 without a page around it | Time |
|---|---|
| Three kinds of lists, three runs each | 0.8 to 1.4 s |
| The same with an invented table of 60,000 spellings (`tools/big_table.sh`) | 1.2 to 1.4 s; the module is then 740,000 bytes packed |
| The same list twice (in Node) | 0.2 s |
| Search in 10,000 rows (in Node) | 37 ms the first time, then 1 to 5 ms |

Other programs ran at the same time.

## What it cannot do

- Tell apart two people with the same whole name when no other column helps. The one wrong pair in the practice lists is such a case.
- Know every name. Names from South Asia are covered better since the real names came in, those from Africa and Europe still thinly, and a rare name next to a known one can be taken for a slip.
- Guess a slip that makes another real name (Salem typed for Saleh). It says "different".
- Translate a trade name outside its word list, or read names in other alphabets.

## Use it

```
./build.sh                                   builds the command and web/lists_engine.wasm, offline
target/release/lists-engine lists a.tsv b.tsv
cargo test --release --offline               118 tests, one for each rule
cargo run --release --offline --example check_names       names whose two spellings do not sound alike: mostly typing mistakes
tools/practice.sh                            practice set with marks
tools/learn/learn.py NAMES.tsv               makes the table of spellings again (tools/learn/README.md)
tools/big_table.sh WORK_FOLDER LISTS         size and time in Chrome with 60,000 invented spellings
./run_exam.sh EXAM_FOLDER ANSWER_FOLDER
```

In a page there is one door, JSON in and JSON out (`web/engine.js`, questions in `src/api.rs`). Each answer has `answer`, `score`, `en`, `ar`, the single `facts`, and for lists the `key` for the memory. A question also has `fits`, all rows that fit. Other questions to it: `columns` (what is in each column), `find` (search in both alphabets, also half words), `equal` (do two cells say the same?) and `key`. In the sentences every name stands between U+2068 and U+2069, so that it keeps its own direction. Run it in a worker, so that the page stays free for the one or two seconds.

AI tools helped in the process.
