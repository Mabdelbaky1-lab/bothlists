# The page

`node build.mjs` puts everything into one file, `../dist/index.html`: our matcher as WebAssembly, the fonts, the words, the code. No package is needed.

| | |
|---|---|
| `src/words.js` | every sentence, English and Arabic |
| `src/example.js` | the invented people and companies |
| `src/app.js`, `src/style.css` | the page |
| `src/worker.js` | runs the matcher beside the page |
| `src/differ.js` | which columns belong together, and what differs between two rows |
| `src/book.js` | writes the Excel file, and reads last month's answers out of it |
| `lib/table.ts` | opens a file or a text, finds the headings and the entries, leaves out totals |
| `lib/`, the rest | reads Excel, CSV and pasted text. Copied from Zumala and changed in a few places, MIT |
| `fonts/` | IBM Plex Sans and IBM Plex Sans Arabic, SIL Open Font License |

Tests: `./check.sh` in the folder above builds the page and runs all of them side by side. Each one also runs alone, after a build:

| | |
|---|---|
| `test/all.mjs browser webkit` | everything in one browser: chrome, edge, firefox or webkit (Safari's engine on a Mac) |
| `test/way.mjs` | uses the page like a person, from the first click to the Excel file |
| `test/widths.mjs` | eight widths, both languages, light and dark: nothing sticks out, is too small or too pale |
| `test/leaks.mjs` | tries to send a name out |
| `test/office.mjs`, `test/office-page.mjs` | files as offices have them (made by `test/files.py`), without and with a browser |
| `test/excel.py`, `test/book.py` | two readers that share no code with the page look at the Excel files it writes |
| `test/speed.mjs` | two lists of 10,000 rows |
| `test/site.mjs`, `test/texts.mjs` | the two addresses of the site; every word that a stranger reads |
| `test/look.mjs`, `test/picture.mjs` | pictures of every state; the pictures of the first pages |

`way.mjs`, `widths.mjs` and `leaks.mjs` take a browser and a part of a name: `node page/test/way.mjs webkit invoices`.

AI tools helped in the process.
