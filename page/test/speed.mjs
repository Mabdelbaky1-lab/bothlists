// Two lists of 10,000 invented people through the whole page, with known answers: how long, how many are right, how many are wrong.   node page/test/speed.mjs [browser]
// The limits are wide, because the computers of GitHub are slow: they stand against a fault, the times are printed for people.
import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { PYTHON, SAY, run } from './person.mjs'
const slow = process.env.CI ? 4 : 1
await run({
  async 'two lists of 10,000'({ person, ok, folder, kind, say }) {
    const made = spawnSync(PYTHON, ['-I', fileURLToPath(new URL('../../engine/tools/make_lists.py', import.meta.url)), folder + '/big', '10000', '6', 'plain'], { encoding: 'utf8' }); if (made.status) throw new Error(made.stderr)
    const p = await person(); await p.file('a', folder + '/big/a.tsv'); await p.file('b', folder + '/big/b.tsv'); const begin = Date.now(), n = await p.compare(), took = Date.now() - begin
    say(`${took} ms until the answer stands there: ${n.join(' / ')}`); ok(`the answer within ${kind === 'webkit' ? 8 : 5} s`, took < (kind === 'webkit' ? 8000 : 5000) * slow); ok('at most 500 questions', n[1] <= 500)
    // One answer, measured inside the page from the key to the next picture on the screen.
    // The hidden window of webkit lets a clock tick once a second, so nothing is measured there.
    const one = await p.js(`const t = performance.now(), first = counts()[0]; $('#yes, #pick-0').click(); while (counts()[0] === first) await new Promise(r => setTimeout(r, 0)); return performance.now() - t`); if (kind !== 'webkit') { say(`${Math.round(one)} ms for one answer`); ok('one answer within 100 ms', one < 100 * slow) } await p.press('#undo')
    const t = Date.now(), { book } = await p.save(folder, 'big.xlsx'); say(`${Date.now() - t} ms for the Excel file`); const truth = new Set(readFileSync(folder + '/big/truth.tsv', 'utf8').trim().split('\n'))
    const same = book.sheet(p.words(SAY.excel.sheets.same)).rows.slice(1), wrong = same.filter(row => !truth.has(`${row[0] - 1}\t${row[1] - 1}`)).length; say(`${same.length - wrong} right, ${wrong} wrong of ${truth.size} (our own invented lists, no proof for real ones)`)
    ok('at most 1 of 100 is wrong here', wrong * 100 <= same.length); ok('at least 8 of 10 are found', same.length - wrong >= truth.size * .8); ok('every row of A stands on one sheet', new Set([...same, ...book.sheet(p.words(SAY.excel.sheets.unsure)).rows.slice(1), ...book.sheet(p.words(SAY.excel.sheets.a)).rows.slice(1)].map(row => row[0])).size, 10000)
  },
})
