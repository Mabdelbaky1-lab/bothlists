// The whole way of a person through the page.   node page/test/way.mjs [chrome|edge|firefox|webkit] [part of a name]
import { readdirSync } from 'node:fs'
import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { Person, SAY, readBook, run } from './person.mjs'
import { FINISHED } from './serve.mjs'
const at = (folder, name) => path.join(folder, name)
/** The sheet for the rows that stand in one list only. */
const only = (p, side) => p.words(SAY.excel.sheets[side])
const parts = {
  async 'the example, by keyboard'({ person, ok, folder }) {
    const p = await person(); await p.press(SAY.example); const first = await p.result(), who = () => p.text('.quest .tile')
    ok('every group has something', first.every(n => n > 0)); ok('more are the same than doubtful', first[0] > first[1])
    const one = await who(); await p.key('1'); const second = await p.counts(); ok('1 = yes: one more is the same, one question less', [second[0], second[1]], [first[0] + 1, first[1] - 1]); ok('the next question', one !== await who())
    const two = await who(); await p.key('Backspace'); ok('Backspace = undo', await p.counts(), first); ok('the same question again', await who(), one); await p.key('1'); ok('and forward again', await who(), two)
    await p.key('2'); ok('2 means nothing here', await p.counts(), second); await p.key('0'); const third = await p.counts(); ok('0 = no', [third[0], third[1]], [second[0], second[1] - 1])
    await p.answerAll()
    ok('finished', (await p.text('.quest')).includes(p.words(SAY.done))); const end = await p.counts()
    ok('the memory holds no letter of a name', /[\u0600-\u06ff]|[a-z]{3,}.* /i.test(await p.js(`return localStorage.getItem('bothlists.answers')`)), false)
    await p.open(); await p.press(SAY.example); ok('answers are remembered after loading again', await p.result(), end)
    await p.press(SAY.again); await p.js(`await until(() => counts()[1] === ${first[1]}, 'the questions again')`); ok('ask me again', await p.counts(), first)
    const { book, title } = await p.save(folder, 'example-en.xlsx'); ok('name of the file', /^[a-z]+(-.+)?-\d{4}-\d\d-\d\d\.xlsx$/.test(title) || title); ok('as many rows as the page says', book.sheet(p.words(SAY.excel.sheets.same)).rows.length - 1, first[0])
  },
  async 'the example in Arabic'({ person, ok, folder }) {
    const p = await person({ lang: 'ar' }); ok('right to left', await p.js('return [document.documentElement.lang, document.documentElement.dir]'), ['ar', 'rtl'])
    await p.press(SAY.example); const n = await p.result(); await p.answer(true); ok('yes', (await p.counts())[0], n[0] + 1)
    const { book } = await p.save(folder, 'example-ar.xlsx'); ok('every sheet runs from right to left', book.sheets.filter(s => !s.hidden && !s.rtl).map(s => s.name), []); ok('Arabic names of the sheets', book.sheets[1].name, SAY.excel.sheets.same.ar)
    await p.press('#language'); ok('the language changes, the answers stay', [await p.js('return document.documentElement.dir'), (await p.counts())[0]], ['ltr', n[0] + 1])
  },
  async 'the example with companies'({ person, ok }) {
    const p = await person(); await p.press('#example-c'); const n = await p.result(); ok('groups', n.every(x => x > 0)); ok('the question speaks of companies', (await p.text('.quest')).includes(p.words(SAY.ask.company)))
    await p.group('same'); const all = await p.text('.list'); ok('a translated name is found', all.includes('Blue Palm Trading') && all.includes('النخلة الزرقاء'))
  },
  async 'the plain case: the same spelling'({ person, ok, folder }) {
    const names = ['Nasser Omar Al-Rawi', 'Huda Sami Alnajjar', 'Priya Menon', 'Grace Villanueva', 'Tariq Nabil Shaheen', 'Layla Kamal Bawazir'], p = await person()
    ok('two lists in another order, one missing on each side', await p.pasted([...names, 'Peter Longfield'], ['Amara Bright', ...names.toReversed()]), [6, 0, 1, 1])
    await p.group('a'); ok('only in A', (await p.text('.list')).includes('Peter Longfield')); await p.group('b'); ok('only in B', (await p.text('.list')).includes('Amara Bright'))
    const { book } = await p.save(folder, 'plain.xlsx'); ok('the sheet for A holds one row', book.sheet(p.words(SAY.excel.sheets.a)).rows.length, 2)
  },
  async 'own files'({ person, ok, folder }) {
    const p = await person(); await p.file('a', at(folder, 'staff.xlsx')); await p.file('b', at(folder, 'bank.csv')); const a = await p.text('#half-a')
    ok('title lines are skipped', a.includes(p.words(SAY.rows, 4))); ok('the hidden row is told', a.includes(p.words(SAY.hidden, 1))); for (const role of ['name', 'phone', 'date']) ok('found: ' + role, a.includes(p.words(SAY.roles[role])))
    ok('groups', await p.compare(), [2, 1, 1, 1]); ok('a name with HTML is only text', await p.js(`return $$('#app img').length`), 0)
    const { book } = await p.save(folder, 'own.xlsx'), cells = book.sheet(p.words(SAY.excel.sheets.same)).rows.flat(); ok('the zero in front stays', cells.some(cell => /^07700900141$/.test(cell))); ok('=1+1 is four signs', cells.includes('=1+1')); ok('no formula in the file', book.sheets.map(s => s.formulas).filter(Boolean), [])
    ok('nothing in the file reaches out', book.connections, false)
  },
  async 'pasted names, family first, and an old file'({ person, ok, folder }) {
    const p = await person(); await p.file('a', at(folder, 'old-arabic.csv')); ok('old Arabic letters, semicolons', (await p.text('#half-a')).includes('هدى سامي النجار'))
    await p.paste('b', 'Al-Rawi, Nasser Omar\nAlnajjar, Huda Sami\nShaheen, Tariq'); ok('three rows, one column', (await p.text('#half-b')).includes('Al-Rawi, Nasser Omar')); ok('it asks for a third column', (await p.text()).includes(p.words(SAY.proof))); ok('groups', await p.compare(), [2, 0, 1, 1])
  },
  async 'wrong files, each with its own sentence'({ person, ok, folder }) {
    const p = await person()
    for (const [file, error] of [['wrong.pdf', 'not-a-list'], ['wrong.png', 'not-a-list'], ['letter.docx', 'not-a-list'], ['binary.dat', 'not-a-list'], ['old.xls', 'old-excel'], ['page.xls', 'old-excel'], ['locked.xlsx', 'locked'], ['broken.xlsx', 'broken'], ['empty.csv', 'empty'], ['blank.csv', 'empty'], ['just-headings.csv', 'empty'], ['long.csv', 'big']]) {
      await p.page.file('#file-a', at(folder, file)); const words = p.words(SAY.errors[error]); let said = await p.js(`let t; for (let i = 0; i < 300; i++) { t = text('#half-a .error'); if (t === flat(${JSON.stringify(words)})) return true; await rest(20) } return t`); ok(file, said)
    }
  },
  async 'the memory can be switched off and emptied'({ person, ok }) {
    const p = await person(); await p.press(SAY.example); const n = await p.result(); await p.answer(true); ok('one is kept', await p.js(`return Object.keys(JSON.parse(localStorage.getItem('bothlists.answers'))).length`), 1)
    await p.press(p.words(SAY.forget, 1)); ok('all forgotten', await p.js(`return localStorage.getItem('bothlists.answers')`), null); await p.press('#memory'); await p.answer(true); ok('off: nothing is kept', await p.js(`return localStorage.getItem('bothlists.answers')`), null)
    await p.open(); await p.press(SAY.example); ok('off: asked again', await p.result(), n)
  },
  async 'two columns of numbers'({ person, ok, folder }) {
    const p = await person(), n = await p.pasted(['400123', '400124', '400125', '400126', '400127'], ['400126', '400123', '400127', '400988', '400125'])
    ok('four are in both, one only in A, one only in B', n, [4, 0, 1, 1]); await p.group('a'); ok('the missing one', (await p.text('.singles')).includes('400124'))
    const { book } = await p.save(folder, 'numbers.xlsx'); ok('and in the file', book.sheet(only(p, 'a')).rows[1].includes('400124') || book.sheet(only(p, 'a')).rows[1])
  },
  async 'a whole column lost its zeros: one button for all'({ person, ok }) {
    const p = await person(), ids = Array.from({ length: 60 }, (_, i) => 41 + i * 97), n = await p.pasted([['Staff no', 'Amount'], ...ids.map((id, i) => [String(id).padStart(6, '0'), 100 + i]), ['990001', 5]], [['Staff no', 'Amount'], ...ids.map((id, i) => [id, 100 + i]), ['990010', 5]])
    ok('all are doubtful', [n[0], n[2], n[3]], [0, 0, 0]); await p.press('#all-zeros'); ok('60 are answered, the swapped digits are still asked', await p.counts(), [60, 1, 0, 0]); ok('the button is gone', await p.js(`return !!$('#all-zeros')`), false)
    ok('all are remembered', await p.js(`return Object.keys(JSON.parse(localStorage.getItem('bothlists.answers'))).length`), 60)
    await p.press('#undo'); ok('one undo for all', await p.counts(), n); ok('and nothing is remembered', await p.js(`return localStorage.getItem('bothlists.answers')`), null)
    ok('0045 and 45 in one list, 045 in the other: still a question', await (async () => { await p.open({ fresh: true }); await p.pasted(['0045', '45', '0077', '0088'], ['045', '77', '88']); return p.js(`return text('#all-zeros')`) })(), p.words(SAY.allZeros, 2))
  },
  async 'two lists of invoices'({ person, ok, folder }) {
    const p = await person(), a = [['Invoice no', 'Date', 'Amount'], ['INV-0041', '01/12/2026', '1,250.00'], ['INV-0042', '02/12/2026', '300.00'], ['INV-0043', '03/12/2026', '80.50'], ['INV-0044', '04/12/2026', '999.00'], ['INV-0045', '05/12/2026', '640.00'], ['INV-0046', '06/12/2026', '75.00']]
    const b = [['Invoice', 'Date', 'Total'], ['inv 0043', '2026-12-03', '80.5'], ['INV0041', '2026-12-01', '1250'], ['INV-0045', '2026-12-05', '604.00'], ['INV-42', '2026-12-02', '300'], ['INV-0971', '2026-12-28', '18.00'], ['INV-0046', '2026-12-06', '٧٥']]
    ok('four the same, lost zeros are asked', await p.pasted(a, b), [4, 1, 1, 1]); ok('the question speaks of numbers', (await p.text('.quest')).includes(p.words(SAY.ask.code))); await p.answer(true)
    await p.group('same'); await p.press('#part-differs'); const list = await p.text('.list'); ok('one amount differs, dates and other writings do not', [await p.js(`return $$('#found .match').length`), list.includes('640.00') && list.includes('604.00')], [1, true])
    const rows = (await p.save(folder, 'invoices.xlsx')).book.sheet(p.words(SAY.excel.sheets.differs)).rows; ok('the difference is a number in the file', [rows.length, rows[1].at(-1)], [2, -36])
  },
  async 'the same people, another salary and another account'({ person, ok, folder }) {
    const p = await person(), a = [['Name', 'Salary', 'IBAN', 'City'], ['Nasser Omar Al-Rawi', '5,000', 'XX00 0001', 'Riyadh'], ['Huda Sami Alnajjar', '7,200', 'XX00 0002', 'Jeddah'], ['Tariq Nabil Shaheen', '6,100', 'XX00 0003', 'Tabuk'], ['Layla Kamal Bawazir', '8,000', 'XX00 0004', 'Abha']]
    const b = [['اسم الموظف', 'الراتب', 'الآيبان', 'المدينة'], ['ليلى كمال باوزير', '٨٠٠٠', 'XX000004', 'أبها'], ['ناصر عمر الراوي', '5500', 'XX000001', 'الرياض'], ['طارق نبيل شاهين', '6100.00', 'XX000009', 'تبوك'], ['هدى سامي النجار', '', 'XX000002', 'الدمام']]
    ok('all four are found', (await p.pasted(a, b))[0], 4); await p.group('same'); await p.press('#part-differs'); ok('three rows differ', await p.js(`return $$('#found .match').length`), 3)
    const { book } = await p.save(folder, 'differs.xlsx'), rows = book.sheet(p.words(SAY.excel.sheets.differs)).rows.slice(1), has = (...cells) => rows.some(row => cells.every(cell => row.some(x => String(x).replace(/[ ,]/g, '') === String(cell))))
    ok('500 more', has('5000', '5500', 500)); ok('another account', has('XX000003', 'XX000009')); ok('another town', has('Jeddah', 'الدمام')); ok('an empty cell is told', rows.some(row => row.includes('') && row.some(x => String(x).replace(',', '') === '7200'))); ok('nothing else', rows.length, 4)
    await p.press('#open-ties'); await p.js(`const s = $('#tie-to-1'); s.value = '-1'; s.dispatchEvent(new Event('change', { bubbles: true })); await until(() => $$('#found .match').length === 2, 'two rows without the salary')`)
  },
  async 'another value stands before an empty cell, on the page and in the file'({ person, ok, folder }) {
    const p = await person(); await p.pasted([['Name', 'Amount'], ['Huda Sami Alnajjar', '700'], ['Nasser Omar Al-Rawi', '500']], [['Name', 'Amount'], ['Huda Sami Alnajjar', ''], ['Nasser Omar Al-Rawi', '505']])
    await p.press('#part-differs'); ok('on the page', (await p.text('#found .match')).includes('Nasser')); ok('in the file', (await p.save(folder, 'first.xlsx')).book.sheet(p.words(SAY.excel.sheets.differs)).rows.slice(1).map(row => row[2].split(' ')[0]), ['Nasser', 'Huda'])
  },
  async 'last month’s Excel file brings the answers back'({ person, ok, folder }) {
    const p = await person(); await p.press(SAY.example); await p.result(); await p.answerAll(); const end = await p.counts(), { file, book } = await p.save(folder, 'memory.xlsx'), memory = book.sheets.at(-1)
    const X = SAY.excel.sheets; ok('the sheets in their order', book.sheets.map(s => s.name).filter(name => name !== p.words(X.twice)), [...[X.about, X.same, X.differs, X.unsure].map(w => p.words(w)), 'Only in Staff', 'Only in Bank', p.words(X.memory)]); ok('a hidden sheet at the end', [memory.name, memory.hidden, memory.rows[0][0]], [p.words(SAY.excel.sheets.memory), true, 'bothlists 1']); ok('it holds codes and answers, no name', memory.rows.slice(1).filter(row => !/^[0-9a-f]{32}$/.test(row[0]) || !/^(same|different)$/.test(row[1])), [])
    const other = await person({ lang: 'ar' }); await other.page.file('#file-a', file); await other.js(`await until(() => $('#undo-last'), 'the answers are taken over')`); await other.press(SAY.example); ok('another browser, another language: the same groups, no question twice', await other.result(), end)
  },
  async 'matching by hand'({ person, ok, folder }) {
    const p = await person(), n = await p.pasted(['Nasser Omar Al-Rawi', 'Yaser Hassan Atiyah', 'Huda Sami Alnajjar'], ['هدى سامي النجار', 'ناصر عمر الراوي', 'أبو كريم']); ok('one is left on each side', n, [2, 0, 1, 1])
    const match = async () => { await p.group('a'); await p.press(p.words(SAY.find, p.words(SAY.inB))); await p.js(`await until(() => $('dialog[open] #hand-search'), 'the search'); const e = $('#hand-search'); e.value = 'karim'; e.dispatchEvent(new Event('input', { bubbles: true })); await until(() => $$('button.hit').length === 1 && text('button.hit').includes('كريم'), 'English letters find كريم')`); await p.press('.hit'); await p.js(`await until(() => counts()[0] === 3, 'three pairs')`) }
    await match(); ok('both leave their groups', await p.counts(), [3, 0, 0, 0]); await p.press('#toast-back'); ok('undone', await p.counts(), n); await match()
    const rows = (await p.save(folder, 'hand.xlsx')).book.sheet(p.words(SAY.excel.sheets.same)).rows; ok('decided by: you', rows.filter(row => row.at(-1) === p.words(SAY.you)).length, 1)
  },
  async 'by hand: who has no partner yet comes first'({ person, ok }) {
    const own = ['Saad', 'Omar', 'Fahd', 'Sami', 'Tariq', 'Nabil', 'Kamal', 'Walid', 'Hani', 'Khaled'], p = await person(), n = await p.pasted([...own.map(x => `Hind ${x} Alharbi`), 'Hind Adel Bawazir'], [...own.map(x => `Hind ${x} Alharbi`), 'Hind Longfield'])
    ok('ten are found, one is left on each side', [n[0], n[2] + n[1], n[3] + n[1]], [10, 1, 1]); await p.group('a'); await p.press(p.words(SAY.find, p.words(SAY.inB))); await p.js(`await until(() => $('.hit'), 'the rows')`); ok('the free one stands above the ten others', [await p.text('.hit'), await p.js(`return $$('button.hit').length`)].map(x => String(x).includes('Longfield') || x), [true, 1])
  },
  async 'two people with one name: next month they are asked again'({ person, ok, folder }) {
    const a = [['Name', 'Salary'], ['MOHAMMED RIZWAN', '3800'], ['MOHAMMED RIZWAN', '1650'], ['SAMEH GHONEIM', '2000']], b = rows => [['الاسم', 'الراتب'], ...rows], [one, two, other] = [['محمد رضوان', '3800'], ['محمد رضوان', '1650'], ['سامح غنيم', '2000']]
    const p = await person(); await p.pasted(a, b([one, two, other])); ok('two questions', (await p.counts())[1], 3 - (await p.counts())[0]); ok('the row with the same salary stands first', (await p.text('#pick-0')).includes('3800'))
    await p.answerAll(); ok('all three', (await p.counts())[0], 3); await p.group('same'); ok('nothing differs', await p.js(`return $$('.match .other').length`), 0)
    await p.press('#back'); await p.js(`$('#kind-person').click()`); ok('compared again with the page still open: the answers stay', (await p.compare())[0], 3)
    const { book } = await p.save(folder, 'namesakes.xlsx'); ok('the file keeps no answer that could join them wrongly', book.sheets.some(s => s.hidden && s.rows.length > 2), false)
    await p.open(); const again = await p.pasted(a, b([two, other, one])); ok('asked again', again[1] >= 2 || again); await p.group('same'); ok('nobody is called decided who was not', /MOHAMMED/.test(await p.text('#found')), false)
  },
  async 'the amount stands where a person looks for somebody'({ person, ok, folder }) {
    const p = await person(); await p.pasted([['Name', 'Salary'], ['Nasser Omar Al-Rawi', '5,000'], ['Yaser Hassan Atiyah', '4,100']], [['Name', 'Amount'], ['Nasser Omar Al-Rawi', '5000'], ['Hassan Quill', '900'], ['Hassan Brack', '4100']])
    await p.group('a'); ok('on the card', (await p.text('.single')).includes('4,100')); await p.press('.single .link'); await p.js(`await until(() => $('.hit'), 'the rows')`); ok('the same amount stands first', (await p.text('.hit')).includes('Brack')); ok('with its amount', (await p.text('.hit')).includes('4100')); await p.press('#hand-close')
    const now = await p.counts(), X = SAY.excel.sheets, about = (await p.save(folder, 'summary.xlsx')).book.sheets[0].rows, of = words => about.find(([head]) => head === p.words(words))?.[1]; ok('the summary says the numbers of the page, and they differ', [of(X.same), of(X.a), of(X.b), now[2] !== now[3]], [now[0], now[2], now[3], true])
  },
  async 'one name twice with one amount: perhaps paid twice'({ person, ok, folder }) {
    const p = await person(), n = await p.pasted([['Name', 'Salary'], ['Arnel Soriano Mendoza', '2450'], ['Huda Sami Alnajjar', '700'], ['Huda Sami Alnajjar', '900']], [['Name', 'Amount'], ['Arnel Soriano Mendoza', '2,450.00'], ['ARNEL SORIANO MENDOZA', '2450'], ['Huda Sami Alnajjar', '700']])
    ok('one question', n[1], 1); ok('it says what may have happened', await p.text('#both-same'), p.words(SAY.bothSame)); ok('and so does the list of names that stand twice', (await p.text('.doubles')).includes(p.words(SAY.paidTimes, 1)))
    const rows = (await p.save(folder, 'twice.xlsx')).book.sheet(p.words(SAY.excel.sheets.twice)).rows; ok('in the file, with the amounts', rows.filter(row => row.at(-1) === p.words(SAY.paidTwice)).map(row => row.at(-2)), [2450, 2450])
    await p.press('#pick-0'); await p.settle(); await p.group('b'); ok('the second payment says where the first one is', (await p.text('.single')).includes(p.words(SAY.also, 2)))
  },
  async 'dates of invoices are no difference, and what is something else is not compared'({ person, ok }) {
    const days = [3, 9, 14, 20, 26], a = [['Invoice no', 'Date', 'Amount'], ...days.map(d => [`INV-0${100 + d}`, `${d}/11/2026`, 100 * d])], b = [['Invoice no', 'Date', 'Amount'], ...days.map(d => [`INV-0${100 + d}`, `${d}/12/2026`, d === 9 ? 850 : 100 * d])], p = await person()
    ok('all are found', (await p.pasted(a, b))[0], 5); await p.group('same'); await p.press('#part-differs'); ok('only the short payment', [await p.js(`return $$('#found .match').length`), (await p.text('#found')).includes('50 more')], [1, true])
    await p.press('#back'); await p.press('#open-columns'); ok('the column is called a date', await p.js(`return $('#role-a-1').selectedOptions[0].textContent`), p.words(SAY.day)); await p.js(`const s = $('#role-a-2'); s.value = 'other'; s.dispatchEvent(new Event('change', { bubbles: true }))`)
    await p.compare(); await p.group('same'); ok('something else: not compared', await p.js(`return $('#part-differs b').textContent`), '0')
  },
  async 'bare invoice numbers: one button, but not where the amount differs'({ person, ok }) {
    const no = [20413, 20729, 21029, 23341, 25877, 26105], p = await person(), n = await p.pasted([['Invoice no', 'Amount'], ...no.map(x => [`INV-0${x}`, x])], [['Reference', 'Amount'], ...no.map((x, i) => [i % 2 ? `#0${x}` : String(x), i ? x : 5])])
    ok('none is called unpaid', n, [0, 6, 0, 0]); ok('five have the same amount', await p.text('#all-zeros'), p.words(SAY.allZeros, 5)); await p.press('#all-zeros'); ok('the sixth is still asked', await p.counts(), [5, 1, 0, 0])
  },
  async 'nothing agrees: the page says so'({ person, ok }) {
    const no = [20413, 20729, 21029, 23341, 25877, 26105], a = [['Invoice no', 'Amount'], ...no.map(x => [`INV-0${x}`, x])], b = [['Date', 'Description', 'Credit'], ...no.map((x, i) => [`2026-12-0${i + 1}`, `TRF FROM CUSTOMER ${i} REF INV-0${x} THANKS`, x])]
    const p = await person(); await p.paste('a', a); await p.paste('b', b); await p.press('#compare'); ok('without a column of numbers it tells what to do', (await p.text('.alarm')), p.words(SAY.errors['no-key']))
    await p.js(`const s = $('#role-b-1'); s.value = 'code'; s.dispatchEvent(new Event('change', { bubbles: true }))`); await p.compare(); ok('with the wrong column too', (await p.text('#nothing')).startsWith(p.words(SAY.nothingCode))); await p.press('#to-columns'); ok('the way back to the columns', await p.js(`return !!$('#columns')`))
    await p.open({ fresh: true }); await p.pasted(no.map(x => `INV-${x}`), no.map(x => `INV-${x}`)); ok('no alarm where all is well', await p.js(`return !!$('#nothing')`), false)
  },
  async 'after the last question the open rows are not hidden'({ person, ok }) {
    // forty people, in the second list without the father's name; ten names fit two rows
    const own = ['Nasser', 'Huda', 'Tariq', 'Layla', 'Walid', 'Muna', 'Fahd', 'Rania', 'Saad', 'Dana'], family = ['Alrawi', 'Alnajjar', 'Alshehri', 'Bawazir'], p = await person({ lang: 'ar' })
    const all = own.flatMap(x => family.map(y => [x, y])), n = await p.pasted(all.map(([x, y], i) => `${x} ${['Omar', 'Sami', 'Kamal'][i % 3]} ${y}`), all.map(([x, y]) => `${x} ${y}`)); ok('ten questions, thirty wait', n, [0, 10, 0, 0])
    for (let i = 0; i < 10; i++) { await p.press('#no'); await p.settle() } ok('the heading says how many are open', (await p.text('.quest h2')), p.words(SAY.stillOpen, 30)); ok('and the big button goes on', await p.js(`return $$('.btn.main').map(e => e.id)`), ['more'])
    ok('it can be heard', await p.js(`return text('#news')`), p.words(SAY.stillOpen, 30)); ok('one button for all with the same reason', await p.text('#all-fathers'), p.words(SAY.allFathers, 30)); await p.press('#all-fathers'); ok('all are answered', (await p.counts()).slice(0, 2), [30, 0]); await p.press('#undo'); ok('one undo', (await p.counts())[0], 0)
  },
  async 'answers from a file can be taken back'({ person, ok, folder }) {
    const p = await person(), a = ['Nasser Al-Rawi', 'Huda Sami Alnajjar'], b = ['ناصر عمر الراوي', 'هدى سامي النجار']; await p.pasted(a, b); await p.answerAll(); const { file } = await p.save(folder, 'back.xlsx')
    const other = await person(); await other.paste('a', a); await other.paste('b', b); await other.page.file('#file-last', file); await other.js(`await until(() => $('#undo-last'), 'the answers')`); ok('used', await other.compare(), [2, 0, 0, 0])
    await other.press('#back'); await other.press('#undo-last'); ok('the old result is gone', await other.text('#compare'), p.words(SAY.compare)); ok('and the question is back', await other.compare(), [1, 1, 0, 0])
  },
  async 'the newest file wins, and two files find two places'({ person, ok, kind }) {
    // files that a slow disk gives late
    const drop = `const list = (name, who, wait = 0) => { const f = new File(['Name\\n' + who], name, { type: 'text/csv' }), read = f.arrayBuffer.bind(f); f.arrayBuffer = async () => { await rest(wait); return read() }; return f }, let_go = (where, ...files) => { const e = new Event('drop', { bubbles: true, cancelable: true }); e.dataTransfer = { files, getData: () => '' }; where.dispatchEvent(e) }, names = () => ['a', 'b'].map(side => text('#half-' + side + ' .file')), wait = () => until(() => !$('#half-a [role=status], #half-b [role=status]'), 'both are read');`, p = await person()
    ok('two at once', await p.js(`${drop} let_go(document.body, list('one.csv', 'Nasser Omar'), list('two.csv', 'Huda Sami')); await wait(); return names()`), ['one.csv', 'two.csv'])
    await p.open({ fresh: true }); ok('one after the other beside the tile', await p.js(`${drop} let_go(document.body, list('one.csv', 'Nasser Omar', 300)); let_go(document.body, list('two.csv', 'Huda Sami')); await wait(); return names()`), ['one.csv', 'two.csv'])
    await p.open({ fresh: true }); ok('a slow file does not push out a later one', await p.js(`${drop} let_go($('#half-a'), list('slow.csv', 'Nasser Omar', 400)); let_go($('#half-a'), list('quick.csv', 'Huda Sami')); await until(() => names()[0], 'a file'); const first = names()[0]; await rest(900); return [first, names()[0]]`), ['quick.csv', 'quick.csv'])
  },
  async 'what was left out is told'({ person, ok }) {
    const p = await person(); await p.paste('a', [['Name', ...Array.from({ length: 219 }, (_, i) => `x${i}`)], ['Nasser Omar', ...Array.from({ length: 219 }, (_, i) => i ? 'y' : 'z'.repeat(3000))]]); const said = await p.text('#half-a'); ok('columns', said.includes(p.words(SAY.wide))); ok('letters', said.includes(p.words(SAY.cut, 1)))
  },
  async 'one name in thousands of rows is a wrong column'({ person, ok }) {
    const p = await person(), office = n => [['Name', 'No'], ...Array.from({ length: n }, (_, i) => ['Head Office', i + 5])]; await p.paste('a', office(3000)); await p.paste('b', office(2990)); await p.press('#compare'); ok('told at once', await p.text('.alarm'), p.words(SAY.errors['one-name'], '3,000', 'Head Office'))
  },
  async 'for people who listen, and what the browser keeps'({ person, ok }) {
    const p = await person(); await p.press(SAY.example); const n = await p.result(), first = await p.js(`return text('#news')`); await p.answer(true); const news = await p.js(`return text('#news')`); ok('the next question can be heard', [news !== first, news.includes(await p.js(`return text('.quest .who')`))], [true, true])
    ok('the browser keeps settings and codes, nothing else', await p.js(`return [Object.keys(localStorage).sort(), Object.keys(JSON.parse(localStorage.getItem('bothlists.settings'))).sort(), Object.entries(JSON.parse(localStorage.getItem('bothlists.answers'))).every(([k, v]) => /^[0-9a-f]{32}$/.test(k) && (v === 0 || v === 1))]`), [['bothlists.answers', 'bothlists.settings'], ['lang', 'remember', 'theme'], true])
    await p.group('same'); ok('the question is no longer said', await p.js(`return text('#news')`), ''); ok('no two buttons sound alike', await p.js(`const all = $$('#found button').map(e => e.getAttribute('aria-label') ?? e.textContent); return all.filter((x, i) => all.indexOf(x) !== i)`), []); ok('a list, inside the main part', await p.js(`return [!!$('main ul > li.match'), $$('main').length]`), [true, 1])
    ok('a number is a word of its own', await p.js(`return $('#part-all').textContent`), `${p.words(SAY.all)} ${(await p.counts())[0]}`)
  },
  async 'a name that stands three times: all of them on one tile'({ person, ok }) {
    const p = await person(), n = await p.pasted([['Name', 'Department'], ['Khalid Yousef Al-Shammari', 'Sales'], ['Priya Menon', 'Sales']], [['Name', 'Department'], ['خالد يوسف الشمري', 'Stock'], ['Priya Menon', 'Sales'], ['خالد يوسف الشمري', 'Sales'], ['خالد يوسف الشمري', 'Repairs']])
    ok('one question', [n[0], n[1]], [1, 1]); ok('three rows to choose from', await p.js(`return $$('.quest .choice').length`), 3); const want = await p.js(`return $$('.quest .choice').findIndex(e => /Sales/.test(e.innerText))`); await p.key(String(want + 1)); ok('chosen by its number', await p.counts(), [2, 0, 0, 2])
    await p.group('same'); ok('it is the one from Sales', await p.js(`return $$('#found .match').some(e => (e.innerText.match(/Row 3/) ?? []).length === 1)`))
  },
  async 'a name inside a sentence keeps its own direction'({ person, ok, folder }) {
    for (const lang of ['en', 'ar']) {
      const p = await person({ lang }); await p.pasted(['ناصر عمر الراوي', 'هدى سامي النجار', 'Tariq N. Shaheen'], ['N. Omar Al-Rawi', 'Huda S. Alnajjar', 'طارق نبيل شاهين'])
      // On the page: no sentence may hold bare letters of the other script outside an element (or signs) that keeps the direction.
      const bare = `const strange = ${lang === 'en' ? '/[\u0621-\u064a]/' : '/[A-Za-z]/'}, out = []; let looked = 0; for (const e of $$('.why, .because > span')) { looked++; for (const n of e.childNodes) if (n.nodeType === 3 && strange.test(n.data.replace(/\u2068[^\u2069]*\u2069/g, ''))) out.push(n.data) } return [looked > 0, out]`
      ok(`${lang}: question`, await p.js(bare), [true, []]); await p.answerAll(); await p.group('same'); ok(`${lang}: list`, await p.js(bare), [true, []])
      // In English, the word after the first Arabic name must stand to the right of it. This is what broke before: "The letter N fits 3 ;ناصر names agree."
      if (lang === 'en') ok('the sentence reads from left to right', await p.js(`for (const e of $$('.because > span')) { const names = [...e.querySelectorAll('bdi, [dir]')].filter(b => /[\u0621-\u064a]/.test(b.innerText)); for (const b of names) { const next = b.nextSibling; if (!next || next.nodeType !== 3 || !next.data.trim()) continue; const r = document.createRange(), at = next.data.search(/[^ ]/); r.setStart(next, at); r.setEnd(next, at + 1); const x = r.getBoundingClientRect(), y = b.getBoundingClientRect(); if (Math.abs(x.top - y.top) < 8 && x.left < y.right - 2) return 'after ' + b.innerText + ' comes "' + next.data.slice(0, 12) + '" on the left' } } return true`))
      const { book } = await p.save(folder, `direction-${lang}.xlsx`), other = lang === 'en' ? /[\u0621-\u064a]/ : /[A-Za-z]/, sheet = book.sheet(p.words(SAY.excel.sheets.same)), why = sheet.rows[0].indexOf(p.words(SAY.excel.why))
      ok(`${lang}: in the file every name stands between its signs`, sheet.rows.slice(1).map(row => row[why]).filter(says => other.test(says.replace(/\u2068[^\u2069]*\u2069/g, ''))), []); if (lang === 'ar') ok('an Arabic sentence runs from right to left in every program', sheet.rows.slice(1).every(row => /^\u200f.*\.\u200f$/.test(row[why]))); ok(`${lang}: there is such a name`, sheet.rows.slice(1).some(row => /\u2068/.test(row[why])))
    }
  },
  async 'own names for the lists, a third sheet, back without loss'({ person, ok, folder }) {
    const p = await person(); await p.pasted(['Nasser Omar Al-Rawi', 'Peter Longfield'], ['ناصر عمر الراوي', 'Amara Bright']); await p.press('#back'); await p.press('#name-a'); await p.js(`const e = $('#call-a'); e.value = 'Payroll'; e.dispatchEvent(new Event('input', { bubbles: true }))`)
    ok('the result carries the name', [(await p.compare())[0], (await p.text('#group-a')).includes('Payroll')], [1, true]); const { book } = await p.save(folder, 'called.xlsx'); ok('and so do the headings of the file', book.sheets[1].rows[0].some(cell => cell.includes('Payroll'))); ok('and the sheets', book.sheet('Only in Payroll').rows[1].includes('Peter Longfield'))
    // names that Excel does not take: too long, with strange signs, the same for both lists, or the name of another sheet
    for (const [i, name] of ["Staff [new]: January/2027'", 'same', 'قائمة: الرواتب؟ الجديدة *'].entries()) {
      for (const side of ['a', 'b']) { await p.press('#back'); await p.press('#name-' + side); await p.js(`const e = $('#call-${side}'); e.value = ${JSON.stringify(name)}; e.dispatchEvent(new Event('input', { bubbles: true }))`); await p.compare() }
      const { sheets } = (await p.save(folder, `called-${i}.xlsx`)).book, lonely = sheets.filter(s => s.rows.flat().some(cell => /^(Peter Longfield|Amara Bright)$/.test(cell))); ok('two sheets with their own names: ' + name, lonely.length, 2)
    }
  },
  async 'by keyboard alone'({ person, ok, kind, say }) {
    if (kind === 'webkit') return say('not run: this driver cannot press a real key')
    const p = await person(), at = () => p.js(`const e = document.activeElement; return [e.id, e.matches(':focus-visible') && getComputedStyle(e).outlineStyle !== 'none' && parseFloat(getComputedStyle(e).outlineWidth) >= 2]`), to = async id => { for (let i = 0; i < 60; i++) { const [now, shown] = await at(); if (now === id) return shown; await p.page.key('Tab') } return 'never reached' }
    ok('the example is reached, and one sees where one is', await to('example')); await p.page.key('Enter'); const n = await p.result(); await p.key('1'); ok('answered', (await p.counts())[0], n[0] + 1); ok('to the group Same', await to('group-same')); await p.page.key('Enter'); ok('it is open', await p.js(`return $('#group-same').getAttribute('aria-pressed')`), 'true'); ok('to the file', await to('save'))
  },
  async 'a saved copy, opened from the disk, writes a real file'({ ok, browser, kind, folder, say }) {
    if (!['chrome', 'edge'].includes(kind)) return say('not run: only Chrome and Edge let a test choose the folder')
    const page = await browser.page({ w: 1100, h: 800, downloads: folder }), p = new Person(page, pathToFileURL(FINISHED).href, 'en'); await page.go(p.address); await p.press('#example'); await p.result(); await p.press('#save')
    let name; for (let i = 0; i < 200 && !name; i++) { name = readdirSync(folder).find(f => /^comparison-.*\.xlsx$/.test(f)); await p.js('await rest(25)') } ok('the file has arrived', !!name && readBook(at(folder, name)).sheets.length >= 6); ok('no fault', await p.faults(), []); ok('no address was asked', page.requests.filter(url => !/^(file|data|blob):/.test(url)), []); await page.close()
  },
}
await run(parts)
