# What the page may do, and how to report a fault

## The promise

Your lists never leave your computer, and a file that somebody sends you cannot do harm in this page. What is kept, and where, stands in [PRIVACY.md](PRIVACY.md).

## What enforces it

1. **One line in the head of the page** (a content security policy) forbids the browser every connection, every form and every address. The page holds everything it needs: the matcher, the fonts, the words.
2. **That line has gaps.** It does not stop a WebRTC connection, a new window or leaving the page. So a test searches the finished page for all of these words. None may stand in it.
3. **A test attacks the line.** `page/test/leaks.mjs` tells the page to send a name out in 19 ways, to a strange server on the same computer. Nothing may arrive. The same ways are tried without the line, to see that they work.
4. **The matcher cannot reach anything.** It is a WebAssembly module that is given no function at all. It runs in a worker, beside the page.
5. **No package of other people** in the page, the matcher or the tests.

## Lists are not trusted

- What a file is follows from its first bytes, not from its name. There are limits for size, rows, columns and letters, and also for what a packed file may grow to.
- A name is written into the page as text, never as code. `<img onerror=…>` as a name is only a strange name.
- In the Excel file that you save, a text stays a text: `=1+1` is four signs and never a formula. The file has no macro and no link to the outside.

## What is not covered

- The Excel file that you save holds your lists. Who gets it can read them.
- Extensions of your browser can read every page.
- Whoever uses your browser can see how many answers are stored.

## Reporting a fault

Please write through "Report a vulnerability" on the page "Security" of this project on GitHub, not in a public issue, and never with real names. This is the work of one person; you get an answer as soon as possible. Only the newest version is repaired.
