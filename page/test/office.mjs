// Files as offices have them: every one opens rightly or is refused with the right sentence. Then what differs, the Excel file, and last
// month's answers. Runs in Node, without a browser.   node test/office.mjs FILES [FOLDER for the Excel files]
import { readFileSync, writeFileSync } from 'node:fs'
import { frameOf, openFile, openText } from '../lib/table.ts'
import { ListError } from '../lib/list-error.ts'
import { ZipWriter, pause } from '../lib/zip.ts'
import { openEngine } from '../../engine/web/engine.js'
const [folder, out = folder] = process.argv.slice(2), office = `${folder}/office`, read = name => readFileSync(new URL(name, import.meta.url), 'utf8')
const parts = 'tie, differences, differsOf, readAmount, readDates, amountColumns, writeBook, resultSheets, readMemory, isolateNames'
const { tie, differences, differsOf, readAmount, readDates, amountColumns, writeBook, resultSheets, readMemory, isolateNames } = new Function('ZipWriter', 'pause', `${read('../src/differ.js')}\n${read('../src/book.js')}\nreturn { ${parts} }`)(ZipWriter, pause)
const SAY = new Function(`${read('../src/words.js')}\nreturn SAY`)()
let bad = 0, good = 0
const ok = (what, is, want = true) => { if (JSON.stringify(is) === JSON.stringify(want)) return good++; bad++; console.log('BAD ', what, `is ${JSON.stringify(is)}, wanted ${JSON.stringify(want)}`) }
const ask = await openEngine(readFileSync(new URL('../../engine/web/lists_engine.wasm', import.meta.url)))
const rolesOf = (head, rows) => ask({ op: 'columns', rows: [head, ...rows.slice(0, 200)] }).roles

/** The same steps as in the page: open, find the list, guess the columns. */
async function load(path) {
  const sheets = await openFile(new Uint8Array(readFileSync(path))), sheet = sheets.find(({ hidden }) => !hidden) ?? sheets[0], table = await sheet.read()
  if (!table.rows.length) throw new ListError('empty')
  const frame = frameOf(table.rows)
  if (!frame.rows.length) throw new ListError('empty')
  if (frame.rows.length > 20_000) throw new ListError('big')
  return { ...frame, title: path.split('/').at(-1), hidden: table.hiddenRows, places: frame.places.map(i => table.numbers[i]), roles: rolesOf(frame.head, frame.rows), sheets }
}

const expect = JSON.parse(readFileSync(`${office}/expect.json`, 'utf8')), lists = {}
for (const [name, want] of Object.entries(expect)) {
  let list; try { list = await load(`${office}/${name}`) } catch (error) { ok(`${name}: refused`, error.trouble ?? String(error), want.error ?? 'opens'); continue }
  if (want.error) { ok(`${name}: refused`, 'opened', want.error); continue }
  lists[name] = list; const at = title => list.head.indexOf(title)
  ok(`${name}: rows`, list.rows.length, want.rows)
  if (want.first) ok(`${name}: first row in the file`, list.places[0], want.first)
  if (want.last) ok(`${name}: last row in the file`, list.places.at(-1), want.last)
  if (want.left !== undefined) ok(`${name}: lines that are no entries`, list.left.length, want.left)
  if (want.headAt !== undefined) ok(`${name}: headings`, list.headAt, want.headAt)
  if (want.head) ok(`${name}: headings`, list.head, want.head)
  if (want.hidden) ok(`${name}: hidden rows`, list.hidden, want.hidden)
  for (const [r, c, text] of want.cells ?? []) ok(`${name}: row ${r}, column ${c}`, list.rows[r][c], text)
  for (const [title, role] of Object.entries(want.roles ?? {})) ok(`${name}: ${title} is`, list.roles[at(title)], role)
  if (want.amounts) ok(`${name}: amounts`, [...amountColumns(list)].map(c => list.head[c]), want.amounts)
}
console.log(`${Object.keys(expect).length} office files`)
if (process.env.SHOW) for (const [name, list] of Object.entries(lists)) console.log(name, list.head.map((text, c) => `${text}: ${list.roles[c]}`).join(' | '))

// ---- pasted text: what is one column, and what are two
for (const [what, text, width] of [['invoice numbers', 'INV-2026-00105\nINV-2026-00106\nINV-2026-02107', 1], ['the same with a space', 'INV 2026-00105\nINV 2026-00106\nINV 2026-02107\nPO 2026-02107', 1], ['numbers alone', '7001000105\n7001000106', 1], ['orders with a date', 'PO/2026/12/000105\nPO/2026/12/000106\nPO/2026/12/000107', 1],
  ['names and phones', 'Huda Sami +44 7700 900141\nناصر عمر: 07700900142\nTariq 07700900143', 2], ['a name and a phone without a space', 'هدى:07700900141\nناصر:07700900142\nTariq:07700900143', 2], ['mails', 'Huda Sami <huda@example.com>; Omar <omar@example.com>', 2]]) ok(`pasted: ${what}`, (await openText(text)[0].read()).rows[0].length, width)

for (const [what, text, want] of [['family first', 'Alnajjar, Huda Sami\n\n\nAl-Rawi, Nasser\n\nShaheen, Tariq', [1, 4, 6]], ['names with phones', 'Huda Sami: 07700900141\n\nNasser Omar: 07700900142\nTariq Nabil: 07700900143', [1, 3, 4]], ['columns of spaces', 'Huda Sami   7001000105   Riyadh\n\nNasser Omar   7001000106   Jeddah\nTariq Nabil   7001000107   Abha', [1, 3, 4]]]) {
  const table = await openText(text)[0].read(); ok(`empty lines keep the numbers: ${what}`, frameOf(table.rows).places.map(i => table.numbers[i]), want)
}
{ const of = (head, ...cells) => ({ head: ['Name', head], rows: cells.map((x, i) => [`Nasser ${i}`, x]), roles: ['name', 'amount'] })
  ok('basic and net salary are two things', tie(of('Basic salary', '900', '1000', '1100'), of('Net salary', '1300', '1450', '1600')), []); ok('unless they hold the same values', tie(of('Basic salary', '900', '1000', '1100'), of('Net salary', '900', '1000', '1600')).length, 1); ok('salary and net salary', tie(of('Salary', '900', '1000', '1100'), of('Net salary', '1300', '1450', '1600')).length, 1) }

// ---- what differs, row by row
const compare = (one, other, rows = i => i) => {
  const [a, b] = [lists[one], lists[other]], ties = tie(a, b)
  return { ties: ties.map(({ a: x, b: y, kind }) => `${a.head[x]} = ${b.head[y]} (${kind})`), found: a.rows.flatMap((row, i) => differences(row, b.rows[rows(i)], ties).map(({ tie: { a: x }, a: p, b: q, what, by }) => [i, a.head[x], p, q, what, ...(by === undefined ? [] : [by])])) }
}
const pairs = (what, one, other, ties, found) => { const is = compare(one, other); ok(`${what}: columns`, is.ties, ties); ok(`${what}: differences`, is.found, found); const back = compare(other, one); ok(`${what}, turned round`, back.found.length, found.length) }
pairs('payroll and bank', 'payroll-merged.xlsx', 'bank-export.csv', ['Salary Net = Amount (amount)', 'Bank IBAN = Beneficiary IBAN (iban)'], [[1, 'Salary Net', '7600', '8,100.00', 'other', 500]])
pairs('amounts in every way', 'amounts-as-written.csv', 'amounts-real.xlsx', ['Amount = Salary (amount)'], [])
pairs('day first and month first', 'dates-day-first.csv', 'dates-month-first.csv', ['Birth date = Birth date (date)'], [[0, 'Birth date', '13/01/1990', '01/13/1991', 'other']])
pairs('Hijri and Hijri', 'dates-hijri.csv', 'dates-hijri-words.csv', ['تاريخ الميلاد = Birth date (date)'], [[3, 'تاريخ الميلاد', '٦/٠٤/١٤١٠ هـ', '6 ربيع الآخر 1411', 'other']])
pairs('Hijri and ours: nobody knows', 'dates-hijri.csv', 'dates-day-first.csv', ['تاريخ الميلاد = Birth date (date)'], [])
pairs('numbers kept as text', 'amounts-as-text.xlsx', 'bank-fixed-zeros.csv', ['Amount = Amount (amount)'], [])
pairs('invoices', 'invoices.xlsx', 'invoices-ledger.csv', ['Invoice no = Invoice (code)', 'Invoice total = Amount (amount)'], [[5, 'Invoice total', '600', '650', 'other', 50]])
ok('basic salary goes with the bank amount when their values are the same', compare('payroll-merged.xlsx', 'bank-bars.txt'), { ties: ['Salary Basic = Amount (amount)', 'Bank IBAN = IBAN (iban)'], found: [] })
ok('Arabic and English headings', compare('payroll-arabic.xlsx', 'payroll-two-headings.csv').ties, ['الراتب الأساسي = Salary Basic (amount)', 'صافي الراتب = Salary Total (amount)'])

const numbers = { '5,500': 5500, '5,50': 5.5, '5.500,00': 5500, '1,234,567.89': 1234567.89, '12,34,567.00': 1234567, '٥٬٥٠٠٫٢٥': 5500.25, '٥،٥٠٠': 5500, '(500)': -500, '500-': -500, '−500': -500, '- 500 SAR': -500, 'SAR (1,200.00)': -1200, '500 DR': -500, '5 500,00': 5500, '5500/-': 5500, 'ر.س. 5,500': 5500, '5,500 ريال فقط لا غير': 5500, '0': 0, '1.234': 1.234, '⃁ 70': 70, '1,23': 1.23, '': null, '-': null, 'A12': null, '12/12/2026': null, '1,2,3': null, '5,5000': null, '+44 7700 900001': null, '50%': null, '5 apples': null }
for (const [text, value] of Object.entries(numbers)) ok(`amount "${text}"`, readAmount(text)?.value ?? null, value)
const dates = { '2026-12-05': ['g2026-12-05'], '05/12/2026': ['g2026-05-12', 'g2026-12-05'], '٥/١٢/٢٠٢٦ م': ['g2026-05-12', 'g2026-12-05'], '5 ديسمبر 2026': ['g2026-12-05'], 'Dec 5, 2026': ['g2026-12-05'], '5-Dec-26': ['g1926-12-05', 'g2026-12-05'], '2026-12-05T10:30:00': ['g2026-12-05'], '1448/06/15': ['h1448-06-15'], '15/06/1448هـ': ['h1448-06-15'], '15 جمادى الآخرة 1448': ['h1448-06-15'], '46361': ['g2026-12-05'], '20261205': ['g2026-12-05'], '31/02/20': null, 'soon': [], '7001': [], '99/99/2026': [] }
for (const [text, days] of Object.entries(dates)) if (days) ok(`date "${text}"`, [...readDates(text)].sort(), days)
const two = (kind, a, b) => differences([a], [b], [{ a: 0, b: 0, kind }]).map(({ what, by }) => by ?? what)
for (const [kind, a, b, want] of [['amount', '500 USD', '500 SAR', ['other']], ['amount', '', '0.00', []], ['amount', 'لا يوجد', '20', ['missing-a']], ['amount', '0.1', '0.3', [0.2]], ['date', '03/04/2026', '2026-03-04', []], ['date', '03/04/2026', '2026-04-03', []], ['date', '03/04/2026', '2026-05-03', ['other']], ['date', '1448/06/15', '2026-11-25', []],
  ['iban', 'SA00 0000 7001', 'sa0000007001', []], ['iban', 'SA0000007001', 'SA0000007010', ['other']], ['iban', 'SA0000000000007000000001', '7000000001', []], ['iban', 'SA0000000000007000000001', '99', []], ['phone', '07700 900001', '+44 7700 900001', []], ['phone', '07700900001 / 07700900002', '7700900002', []], ['phone', '07700900001', '07700900002', ['other']],
  ['number', '٠٠١٢٣', '123', []], ['code', 'INV-1001', 'inv 1001', []], ['town', 'Riyadh', 'الرياض', []], ['text', 'Nurse', 'ممرض', []], ['text', 'Nurse', 'Driver', ['other']], ['text', 'الإدارة', 'الادارة', []], ['text', '-', '', []], ['text', 'Sales', '', ['missing-b']]]) ok(`${kind} "${a}" and "${b}"`, two(kind, a, b), want)
ok('a staff number is not an account number', tie({ head: ['رقم الموظف'], roles: ['number'], rows: [['1041'], ['1042'], ['1043']] }, { head: ['Account number'], roles: ['number'], rows: [['7001'], ['7002'], ['7003']] }), [])

// ---- the engine is asked once, for all rows
{
  const a = { head: ['Name', 'City', 'Job'], roles: ['name', 'town', 'other'], rows: [['x', 'Riyadh', 'Nurse'], ['y', 'Riyadh', 'Nurse'], ['z', 'Jeddah', 'Driver']], places: [1, 2, 3] }, b = { head: ['الاسم', 'المدينة', 'الوظيفة'], roles: ['name', 'town', 'other'], rows: [['x', 'الرياض', 'ممرض'], ['y', 'الدمام', 'ممرض'], ['z', 'جدة', 'سائق']], places: [1, 2, 3] }
  let calls = 0, asked; const found = await differsOf([0, 1, 2].map(i => ({ a: i, b: i })), a, b, tie(a, b), async question => { calls++; asked = question; return { equal: question.pairs.map(([kind, x, y]) => kind === 'text' ? null : y !== 'الدمام') } })
  ok('one question', [calls, asked.op, asked.pairs.length], [1, 'equal', 5]); ok('only the other town', [...found].map(([i, list]) => [i, list.map(one => one.b)]), [[1, ['الدمام']]])
}

// ---- the whole way: two files, the engine, the Excel file, and the Excel file read again
const nameOf = (list, i) => ['name', 'father', 'grandfather', 'family'].map(role => list.roles.indexOf(role)).filter(c => c >= 0).map(c => list.rows[i][c].trim()).filter(Boolean).join(' ')
async function result(one, other, lang, file, answers = {}) {
  const a = lists[one], b = lists[other], run = ask({ op: 'lists', kind: 'auto', a: { rows: [a.head, ...a.rows], roles: a.roles }, b: { rows: [b.head, ...b.rows], roles: b.roles }, decided: answers })
  for (const pair of run.pairs) { pair.a--; pair.b--; pair.by = pair.answer === 'same' ? 'page' : 'you' }
  // the person says yes to every question
  const same = run.pairs, open = [],  without = (list, side) => list.rows.map((_, i) => i).filter(i => !run.pairs.some(pair => pair[side] === i))
  const ties = tie(a, b), differs = await differsOf(run.pairs, a, b, ties, null)
  const sheets = resultSheets({ lang, SAY, a, b, now: { same, rows: open.map(pair => [pair]), a: without(a, 'a'), b: without(b, 'b') }, pairs: run.pairs, doubles: { a: run.doubles_a, b: run.doubles_b }, ties, differs, answers, made: '2026-12-29', nameOf })
  const bytes = new Uint8Array(await (await writeBook(sheets, lang === 'ar')).arrayBuffer()); writeFileSync(`${out}/${file}`, bytes)
  if (process.env.SHOW) for (const [i, sheet] of sheets.entries()) writeFileSync(`${out}/pic/${i}-${file}`, new Uint8Array(await (await writeBook([{ ...sheet, hidden: false }], lang === 'ar')).arrayBuffer()))
  return { run, sheets, back: await openFile(bytes) }
}
{
  const { run, back } = await result('payroll-merged.xlsx', 'bank-export.csv', 'en', 'result-en.xlsx', { '0123456789abcdef0123456789abcdef': 'same', 'fedcba9876543210fedcba9876543210': 'different' })
  if (process.env.SHOW) console.log(run.pairs.map(p => [p.a, p.b, p.answer, p.en]))
  ok('everybody is found', run.same + run.questions, 8)
  ok('sheets', back.map(({ name, hidden }) => name + (hidden ? ' (hidden)' : '')), ['Summary', 'Same', 'What differs', 'Not sure', 'Only in list A', 'Only in list B', 'Memory (hidden)'])
  const differ = (await back[2].read()).rows; ok('headings of what differs', differ[0], ['Row in A', 'Row in B', 'Name', 'Column', 'In list A', 'In list B', 'Difference (B minus A)'])
  ok('one difference', differ.slice(1), [['6', '8', lists['payroll-merged.xlsx'].rows[1][1], '\u2068Salary Net\u2069 / \u2068Amount\u2069', '7600', '8100', '500']].map(row => row.map(text => text.replace(/[\u2066-\u2069]/g, ''))))
  ok('memory', await readMemory(back), { answers: { '0123456789abcdef0123456789abcdef': 'same', 'fedcba9876543210fedcba9876543210': 'different' } })
}
await result('payroll-arabic.xlsx', 'bank-export.csv', 'ar', 'result-ar.xlsx', { '0123456789abcdef0123456789abcdef': 'same' })
ok('a usual list is no memory', await readMemory(lists['hidden-sheet.xlsx'].sheets), null)
{ // an answer comes back: a pair that is asked today is settled by last month's file
  const first = await result('payroll-two-headings.csv', 'payroll-arabic.xlsx', 'en', 'result-1.xlsx'), key = first.run.pairs[0].key
  const second = await result('payroll-two-headings.csv', 'payroll-arabic.xlsx', 'en', 'result-2.xlsx', { [key]: 'different' }), { answers } = await readMemory(second.back)
  const third = await result('payroll-two-headings.csv', 'payroll-arabic.xlsx', 'en', 'result-3.xlsx', answers)
  ok('the answer of last month is used', [first.run.used.length, third.run.used], [0, [key]])
}
ok('a name keeps its direction', isolateNames('The letter N fits ناصر; 3 names agree.', [{ a: 'N', b: 'ناصر' }, { a: '3' }]), 'The letter \u2068N\u2069 fits \u2068ناصر\u2069; 3 names agree.')
console.log(bad ? `${good} ok, ${bad} BAD` : `all ${good} ok`); process.exit(bad ? 1 : 0)
