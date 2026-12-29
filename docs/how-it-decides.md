# How it decides

This page says in simple words what happens between "Compare" and the answer. [In Arabic](how-it-decides.ar.md). For programmers: [engine/README.md](../engine/README.md).

## Why counting letters is not enough

The usual way counts how many letters differ and draws a line. For Arabic names there is no such line:

| | Alike, by a common measure (0 to 1) | In truth |
|---|---|---|
| محمد and محمود | 0.95 | two people |
| Salem and Saleh | 0.92 | two people |
| Hussein and Hocine | 0.66 | one name |
| محمد and Mohammed | 0.00 | one name |

So the page asks other questions, one after the other.

## 1. What is each word?

The words are brought into one form first. أ, إ and آ count as ا, vowel signs go away, titles and "bin" go away, "Al-" is noted but not compared, and "Abd" belongs to the word after it. Your own text is never changed; this form is only for comparing.

Then each word is looked up in two lists. One says how 10,743 public figures in Wikidata are really written in both alphabets, word by word, and how often each spelling was seen. The other holds more than 3,000 names with their usual spellings, typed by hand.

- **Both words are known:** the lists decide, not the letters. Gamal and جمال are one name. Salem and Saleh are two.
- **One spelling belongs to two names:** Hamid was حميد for 16 people and حامد for 14. Nobody can know, so you are asked.
- **Only one word is known:** the other can be a typing mistake, such as a letter too many or two letters swapped. If the change often makes another real name, you are asked. In the first name and the family name, every mistake except two swapped letters is asked, because Al-Otaibi and Al-Otaiqi are two families.
- **No word is known:** the Arabic letters are laid beside the Latin letters. ق beside q costs nothing, ق beside m costs a lot. Short vowels cost almost nothing, because Arabic does not write them.

## 2. Do the parts fit?

First name is compared with first name, father with father, grandfather with grandfather, family with family.

- **Same:** the first name and two more names agree, or all names on both sides, and nothing speaks against it.
- **Different:** another first name, father, grandfather or family. If the names have only moved by one place, it can be father and son.
- **Ask:** everything between. Only two names agree, one name is only a letter, or the same names stand in another order.

Companies have other parts. Ltd, LLC and شركة are one legal form. Another business, branch or number means another company. A trade name may be translated: Blue Palm is النخلة الزرقاء. A word that the page cannot translate leads to a question, never to "different".

Lists of invoices or item numbers have no names. Spaces, hyphens and capital letters do not count there. One digit more, less or swapped, or a lost zero in front, is asked. So is 20729 for INV-020729. But 2026-1-11 and 2026-11-1 are two numbers.

## 3. How common is the name?

Three names that agree prove a lot if they are rare, and little if half the list has them. The page counts how often each word stands in your two lists, looks up how common it is among the public figures, and takes the more careful of the two. So it estimates how many strangers would fit by chance. It says "same" only if at most one of ten such pairs can be a stranger by this estimate.

## 4. What do the other columns say?

- The same mobile number, ID number, bank account or e-mail turns a question into "same". If the first names are different, it is a question and never "same", because father and son often share a phone.
- If the bank account or ID number of a row stands in another row of the other list, that other row comes first.
- Another birth date turns "same" into a question. Another ID number does so if the two columns have at least some numbers in common; otherwise they hold two different kinds of numbers. A date is a birth date only if the heading says so.
- 12/10/1990 can be read in two ways. One day above 12 in the column settles it for all of them. If none is there, the reason says "may be the same", and the date does not count.
- The salary or amount never makes two rows "same". It says which row to show first when several fit, and it turns "same" into a question when a row beside it fits too and has the right amount.
- A number that stands in more than four rows is probably the number of an office. It does not count.

The reason under each match always says which column decided.

## 5. Which rows belong together?

Each row gets one partner at most. If a name stands several times and no other column helps, all rows that fit are shown together, and you choose.

You get at most one question for 20 rows, but always up to 10. The best chance comes first. All other doubtful rows go on the sheet "Not sure", and you do not have to answer them.

## 6. What differs?

For rows that are the same, the other columns are compared: salary with amount, account with account, birth date with birth date. Columns that are only called "Date" are compared if you choose them, because an invoice and its payment always have two dates. 5,500.00 and ٥٥٠٠ are equal, and so are Riyadh and الرياض. If a text stands in two languages and the page cannot translate it, it says nothing. It does not call it a difference.

## 7. What it remembers

For each answer the page keeps a short code made from the two names and their numbers, and yes or no. The names cannot be read from it. The code stays in your browser and on a hidden sheet of your Excel file. If a name is written in another way next month, the question comes again. It also comes again if the name stands more than once in a list without a number beside it: the code could not say which of the two people you meant.

## How good is this?

The test with real names and its numbers stand in the [README](../README.md#how-often-is-it-wrong). The two lists of names are the heart. When we took one known name in three out of the list typed by hand, up to 1 of 174 pairs of different people was called the same. So a name that stands in neither list is the main danger, and every missing name that somebody reports makes the page better.
