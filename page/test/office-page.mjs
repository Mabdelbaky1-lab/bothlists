// Files as offices have them, in the real page: compare, answer, save, and read the saved file with a second reader (excel.py).   node page/test/office-page.mjs [browser]
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { PYTHON, SAY, run } from './person.mjs'
const reader = fileURLToPath(new URL('excel.py', import.meta.url)), parts = {}
for (const [a, b, lang, same, differ] of [['payroll-merged.xlsx', 'bank-export.csv', 'en', 8, 1], ['payroll-arabic.xlsx', 'arabic-windows.csv', 'ar', 8, 0], ['invoices.xlsx', 'invoices-ledger.csv', 'en', 8, 1], ['payroll-subtotals.xlsx', 'bank-pages.csv', 'en', 8, 0], ['firms.csv', 'firms.csv', 'ar', 4, 0]]) {
  parts[`${a} and ${b}`] = async ({ person, ok, folder }) => {
    const p = await person({ lang }); await p.file('a', `${folder}/office/${a}`); await p.file('b', `${folder}/office/${b}`); await p.compare(); await p.answerAll(); ok('all rows are found', (await p.counts())[0], same)
    const { file, book } = await p.save(folder, `page-${lang}-${a.split('.')[0]}.xlsx`), said = spawnSync(PYTHON, ['-I', reader, file], { encoding: 'utf8' }); ok('the second reader finds nothing wrong', [said.status, /BAD/.test(said.stdout)], [0, false])
    const differs = book.sheets.find(s => s.name === p.words(SAY.excel.sheets.differs)); ok('rows with a difference', differs ? differs.rows.length - 1 : 0, differ)
  }
}
await run(parts)
