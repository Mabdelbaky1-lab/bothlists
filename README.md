# BothLists

**Compare two lists.** Add two Excel or CSV files, or paste two columns. You see who is in both lists, who is missing, and what differs, such as the amount or the bank account. It also works when a name is spelled differently, or stands in Arabic in one list and in English in the other.

[Open the page](https://mabdelbaky1-lab.github.io/bothlists/) or read this [in Arabic](README.ar.md)

![Two halves of a white tile on a dark table. On the left a name from list A in Arabic, on the right the name from list B in English letters. Below: a sentence that says what is doubtful, and two buttons, yes and no.](docs/picture-en.webp)

*One of the doubtful pairs. All people and companies in the pictures and examples are invented.*

It is free, there is no account, and your lists never leave your computer.

## Three steps

1. **Add both lists.** Choose, drop or paste them. The page finds the names, numbers and amounts by itself, and you can correct it.
2. **Answer the doubtful pairs.** "Is this the same person?" Yes, no, or I don't know. Everything else is sorted already, each match with its reason.
3. **Save one Excel file.** It has a sheet for each group: same, what differs, not sure, only in list A, only in list B.

Next month, add the file that you saved: your answers are inside, and the same questions are not asked again.

## What people use it for

| List A | List B | You want to know |
|---|---|---|
| Staff list | Salary file of the bank | Who gets no money? Where is the amount or the account different? |
| Our invoices | Statement of the supplier | Which invoice is missing, which one has a different amount? |
| Our suppliers | Suppliers of a company we bought | Who stands in both, under another spelling or a translated name? |
| Guests | Registrations | Who has not answered? |
| Any column | Any other column | What is in both, what is in only one? |

## What it understands

| In one list | In the other | |
|---|---|---|
| محمد عبدالرحمن العتيبي | Mohammed Abdul Rahman Al-Otaibi | two scripts |
| Hussein | Hocine | one name, two countries |
| شركة النخلة الزرقاء للتجارة | Blue Palm Trading Co. Ltd | a translated company name |
| INV-0042 | inv 42 | asked, because zeros are missing |
| INV-0042 | 42 | asked, because the letters are missing too |
| 5,500.00 | ٥٥٠٠ | the same amount |

Salem and Saleh, or محمد and محمود, differ by one letter and are two people. The page knows that.

## How often is it wrong?

We tested it with real names: public figures and companies from [Wikidata](https://www.wikidata.org), written in Arabic and in English by thousands of volunteers. One half taught the page how names are really spelled. The other half stayed locked away and was used once, for this test:

| | Called "same" | of these wrong | Really in both | found | asked | missed |
|---|---|---|---|---|---|---|
| Two lists of 11,100 people, nothing but names | 5,857 | **13** | 8,310 | 5,844 | 1,799 | 667 |
| 6,000 people and 4,000 look-alikes, pair by pair | 5,009 | **18** | 6,000 | 4,991 | 725 | 284 |
| 493 companies and 300 look-alikes, pair by pair | 297 | **0** | 493 | 297 | 177 | 19 |

Read them with care:

- **In 7 of the 13 wrong pairs, two people have exactly the same name.** Only another column can tell them apart, such as a mobile or ID number.
- "Asked" counts the questions and the sheet "Not sure". The page asks at most one question for 20 rows and puts the rest on that sheet.
- Of 100 names it missed 3 from Saudi Arabia, 4 from Egypt, 4 from India, 9 from Pakistan and 17 from Bangladesh.
- About half of the missed names cannot be known from the name alone, such as a stage name or a title.
- **For 150 rows you may not need this page.** In an earlier test with invented names, a good chatbot did as well or better. The page is made for thousands of rows, and for names that must not leave your computer.

Your own lists can be harder or easier. So check before you pay or delete anything.

## What it cannot do

- Tell two people with the same full name apart, if no other column helps. Add a mobile number, an ID number or a birth date to both lists: it settles most of these.
- Remember an answer about one of two people with the same name and no number. It asks again next month.
- Find an invoice number inside a longer text, as in a bank statement. It says when almost nothing agrees; copy the number into its own column first.
- Know every name. Arabic names are its strength. Names from Bangladesh are missed most often.
- Notice a slip that makes another real name, such as Salem typed for Saleh.
- Translate every trade name. An unknown word leads to a question.
- Read old Excel files (.xls), files with a password, PDF or pictures. It says so, and what to do.
- Compare more than 20,000 rows in one list, or more than two lists at once.

## How it decides

It does not count letters. Each word goes through a list of more than 3,000 names with their usual spellings, then the parts of the name are compared one by one: first name with first name, father with father, family with family. "Same" needs enough parts that agree and nothing that speaks against it. A common name proves less than a rare one. What is left between yes and no is asked. [The whole way on one page](docs/how-it-decides.md).

## Your lists stay with you

The page is one file with everything in it. The rules inside it forbid the browser every connection, and a test tries 19 ways to send a name out: none arrives. You can save the page and open it without internet. More in [PRIVACY.md](PRIVACY.md) and [SECURITY.md](SECURITY.md).

## Build it yourself

```
engine/build.sh
node page/build.mjs
```

The first command builds the matcher (Rust with the target `wasm32-unknown-unknown`), the second one puts the page together (Node 22.13 or newer). Both load nothing from the internet and need no package. The result is `dist/index.html`; a double click opens it. `./check.sh` does the same and runs every test in about a minute.

| | |
|---|---|
| [`engine/`](engine) | the matcher, in Rust: names, companies, whole lists, and the sentence that gives the reason |
| [`page/`](page) | the page, in plain JavaScript, and the readers for Excel, CSV and pasted text |
| [`docs/`](docs) | how it decides, in English and Arabic |

Did it get a name wrong? [Tell us](../../issues/new?template=wrong-match.yml), but never with a real person's name: change the letters that do not matter.

## Licence

[MIT](LICENSE). The fonts IBM Plex Sans and IBM Plex Sans Arabic are under the [SIL Open Font License](page/fonts/OFL-IBM-Plex.txt); see [CREDITS.md](CREDITS.md). AI tools helped in the process.
