// The Excel file: what stands on its sheets, how it is written, and how last month's answers are read again.
// Every text is a text, so 07700900141 keeps its zero and =1+1 is four signs and never a formula. Only amounts are real numbers.
async function writeBook(sheets, rtl) {
  const esc = text => String(text).replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/g, '').replace(/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/g, '').replace(/[&<>"]/g, sign => `&${{ '&': 'amp', '<': 'lt', '>': 'gt', '"': 'quot' }[sign]};`).slice(0, 32000)
  const main = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main', office = 'http://schemas.openxmlformats.org/officeDocument/2006', packed = 'http://schemas.openxmlformats.org/package/2006'
  const type = 'application/vnd.openxmlformats-officedocument.spreadsheetml', head = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
  const letters = n => { let s = ''; for (n++; n; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + (n - 1) % 26) + s; return s }
  // an amount { n: 5500, unit: 'SAR' } is the number 5500 that shows as 5,500.00 SAR. { says } is a sentence and runs in the direction of its language
  const units = new Map([['', 4]]), styleOf = unit => units.get(unit) ?? (units.set(unit, units.size + 4), units.size + 3), shown = value => value?.says ?? (typeof value === 'object' ? value.n.toLocaleString('en-US', { minimumFractionDigits: 2 }) + (value.unit && ' ' + value.unit) : String(value ?? ''))
  const mark = rtl ? '\u200f' : '' // around an Arabic sentence: its full stop stands on the left in every program, also where the style is not read
  const cell = (value, first) => value.says !== undefined ? `<c t="inlineStr" s="3"><is><t xml:space="preserve">${mark}${esc(value.says)}${mark}</t></is></c>` : typeof value === 'object' ? `<c s="${styleOf(value.unit)}"><v>${value.n}</v></c>` : typeof value === 'number' ? `<c${first ? ' s="1"' : ''}><v>${value}</v></c>` : value === '' ? '<c/>' : `<c t="inlineStr" s="${first ? 1 : 2}"><is><t xml:space="preserve">${esc(value)}</t></is></c>`
  const sheet = ({ rows, hidden }, i) => {
    const width = rows[0].length, plain = i === 0
    const widths = rows[0].map((_, c) => { let w = 9; for (const row of rows.length > 400 ? rows.slice(0, 400) : rows) w = Math.max(w, Math.min(c === width - 1 || c === width - 2 ? 70 : 40, shown(row[c]).length * 1.1 + 3)); return w })
    return `<worksheet xmlns="${main}"><sheetViews><sheetView workbookViewId="0"${rtl ? ' rightToLeft="1"' : ''}${plain ? ' tabSelected="1"' : ''}>${plain ? '' : '<pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/>'}</sheetView></sheetViews>`
      + `<cols>${widths.map((w, c) => `<col min="${c + 1}" max="${c + 1}" width="${w.toFixed(1)}" customWidth="1"/>`).join('')}</cols>`
      + `<sheetData>${rows.map((row, r) => `<row r="${r + 1}">${row.map(value => cell(value, r === 0)).join('')}</row>`).join('')}</sheetData>${plain || hidden || rows.length < 2 ? '' : `<autoFilter ref="A1:${letters(width - 1)}${rows.length}"/>`}</worksheet>`
  }
  const amountStyles = () => [...units.keys()].map((unit, i) => `<numFmt numFmtId="${170 + i}" formatCode="${esc(`#,##0.00#${unit && `\\ "${unit}"`}`)}"/>`)
  const names = sheetNames(sheets.map(({ name }) => name)).map(esc), files = {
    '[Content_Types].xml': `<Types xmlns="${packed}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="${type}.sheet.main+xml"/>${sheets.map((_, i) => `<Override PartName="/xl/worksheets/sheet${i + 1}.xml" ContentType="${type}.worksheet+xml"/>`).join('')}<Override PartName="/xl/styles.xml" ContentType="${type}.styles+xml"/></Types>`,
    '_rels/.rels': `<Relationships xmlns="${packed}/relationships"><Relationship Id="rId1" Type="${office}/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>`,
    'xl/_rels/workbook.xml.rels': `<Relationships xmlns="${packed}/relationships">${sheets.map((_, i) => `<Relationship Id="rId${i + 1}" Type="${office}/relationships/worksheet" Target="worksheets/sheet${i + 1}.xml"/>`).join('')}<Relationship Id="rId${sheets.length + 1}" Type="${office}/relationships/styles" Target="styles.xml"/></Relationships>`,
    // Excel keeps the area of every filter as a hidden name too
    'xl/workbook.xml': `<workbook xmlns="${main}" xmlns:r="${office}/relationships"><sheets>${names.map((name, i) => `<sheet name="${name}" sheetId="${i + 1}"${sheets[i].hidden ? ' state="hidden"' : ''} r:id="rId${i + 1}"/>`).join('')}</sheets><definedNames>${sheets.map(({ rows, hidden }, i) => i && rows.length > 1 && !hidden ? `<definedName name="_xlnm._FilterDatabase" localSheetId="${i}" hidden="1">'${names[i].replace(/'/g, "''")}'!$A$1:$${letters(rows[0].length - 1)}$${rows.length}</definedName>` : '').join('')}</definedNames></workbook>`.replace('<definedNames></definedNames>', ''),
  }
  const zip = new ZipWriter()
  for (const [name, data] of Object.entries(files)) await zip.add({ name, data: head + data })
  for (let i = 0; i < sheets.length; i++) { await pause(); await zip.add({ name: `xl/worksheets/sheet${i + 1}.xml`, data: head + sheet(sheets[i], i) }) }
  const reading = `<alignment readingOrder="${rtl ? 2 : 1}"/>`
  const styles = `<styleSheet xmlns="${main}"><numFmts count="${units.size}">${amountStyles().join('')}</numFmts><fonts count="2"><font><sz val="11"/><name val="Arial"/></font><font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Arial"/></font></fonts><fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF0D4B52"/><bgColor indexed="64"/></patternFill></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="${units.size + 4}"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="2" borderId="0" xfId="0" applyFont="1" applyFill="1" applyAlignment="1">${reading}</xf><xf numFmtId="49" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/><xf numFmtId="49" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1" applyAlignment="1">${reading}</xf>${[...units].map((_, i) => `<xf numFmtId="${170 + i}" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>`).join('')}</cellXfs></styleSheet>`
  await zip.add({ name: 'xl/styles.xml', data: head + styles })
  return new Blob([zip.finish()], { type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet' })
}

/** Excel allows 31 letters, not all signs, and no name twice, whatever the person called the lists. */
function sheetNames(names) {
  const used = new Set(), cut = (name, most) => [...name].reduce((all, sign) => all.length + sign.length > most ? all : all + sign, '').trim()
  return names.map(name => {
    const plain = cut(name.replace(/[\\/?*[\]:\p{Cc}]/gu, ' ').replace(/^['\s]+|['\s]+$/g, ''), 31) || 'Sheet'; let own = plain
    for (let n = 2; used.has(own.toLowerCase()); n++) own = cut(plain, 28) + ' ' + n
    used.add(own.toLowerCase()); return own
  })
}

// ---- what stands on the sheets

const MEMORY_MARK = 'bothlists 1', MEMORY_NAMES = ['Memory', 'الذاكرة']

/** A name inside a sentence keeps its own direction: U+2068 before it and U+2069 after it. Otherwise "N fits 3 ;ناصر names agree". */
const isolate = text => text ? `\u2068${text}\u2069` : ''
function isolateNames(sentence, facts) {
  if (sentence.includes('\u2068')) return sentence
  const words = [...new Set((facts ?? []).flatMap(({ a, b }) => [a, b]).filter(word => word && /\p{L}/u.test(word)))].sort((x, y) => y.length - x.length)
  if (!words.length) return sentence
  const any = words.map(word => word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')
  return sentence.replace(new RegExp(`(?<![\\p{L}\\p{N}])(?:${any})(?![\\p{L}\\p{N}])`, 'gu'), isolate)
}

/** Names or numbers that stand several times, with paid: two of the rows have the same amount too. Those come first. */
function paidFirst(list, doubles) {
  const at = list.roles.indexOf('amount'), sum = i => at < 0 ? undefined : readAmount(list.rows[i - 1][at])?.value
  return doubles.map(({ rows }) => { const sums = rows.map(sum).filter(Boolean); return { rows, paid: new Set(sums).size < sums.length } }).sort((x, y) => y.paid - x.paid)
}

/**
 * All sheets in their order. a, b: { title, head, rows, roles, places }. now: the groups of the page. pairs: run.pairs. doubles: { a, b } with
 * the rows from 1 on, as the engine gives them. ties, differs: from differ.js. answers: { key: 'same' | 'different' } for the hidden sheet.
 * SAY: all words of the page. nameOf(list, i): the whole name of a row.
 */
function resultSheets({ lang, SAY, a, b, now, pairs, doubles, ties = [], differs = new Map(), answers = {}, made, nameOf }) {
  const say = (words, ...values) => { const w = words[lang]; return typeof w === 'function' ? w(...values) : w }, X = SAY.excel
  const headOf = (list, c) => list.head[c] || say(SAY.column, c + 1), heads = (list, mark) => list.head.map((_, c) => mark + headOf(list, c))
  const amounts = new Map([[a, amountColumns(a)], [b, amountColumns(b)]])
  for (const { a: x, b: y, kind } of ties) if (kind === 'amount') { amounts.get(a).add(x); amounts.get(b).add(y) }
  /** A number that Excel can add up. What is no amount, or has more digits than Excel keeps, stays as it was written. */
  const money = text => { const read = readAmount(text); return read && text.replace(/\D/g, '').length < 16 ? { n: read.value, unit: read.unit.replace(/["\\]/g, '').slice(0, 20) } : text }
  const cells = (list, i) => list.rows[i].map((text, c) => amounts.get(list).has(c) ? money(text) : text)
  // a list of invoices has no names: there the number says which row it is
  const code = ['name', 'name2'].some(role => a.roles.includes(role)) ? -1 : ['code', 'number', 'iban', 'email', 'phone'].map(role => a.roles.indexOf(role)).find(c => c >= 0) ?? -1, nameHead = code < 0 ? say(SAY.roles.name) : headOf(a, code)
  const why = pair => ({ says: isolateNames(lang === 'ar' ? pair.ar : pair.en, pair.facts) })
  const both = (some, by) => [[say(X.rowA), say(X.rowB), ...heads(a, say(X.inA)), ...heads(b, say(X.inB)), say(X.why), ...(by ? [say(X.by)] : [])],
    ...some.map(pair => [a.places[pair.a], b.places[pair.b], ...cells(a, pair.a), ...cells(b, pair.b), why(pair), ...(by ? [say(pair.by === 'you' ? SAY.you : SAY.byPage)] : [])])]
  const only = (list, rows) => [[say(X.row), ...heads(list, '')], ...rows.map(i => [list.places[i], ...cells(list, i)])]
  // the same name with the same amount comes first: perhaps somebody was paid twice
  const twice = [['a', a, SAY.listA], ['b', b, SAY.listB]].flatMap(([side, list, title]) => { const at = list.roles.indexOf('amount'); return paidFirst(list, doubles[side]).flatMap(({ rows, paid }, g) => rows.map(i => [say(title), g + 1, list.places[i - 1], nameOf(list, i - 1), at < 0 ? '' : money(list.rows[i - 1][at]), paid ? say(SAY.paidTwice) : ''])) })
  const column = ({ a: x, b: y }) => { const [one, two] = [headOf(a, x), headOf(b, y)]; return one === two ? one : `${isolate(one)} / ${isolate(two)}` }
  const place = new Map(pairs.map((pair, i) => [pair, i])), lines = now.same.map(pair => [pair, differs.get(place.get(pair)) ?? []])
  // as on the page: another value counts more than an empty cell
  const isOther = ([, found]) => found.some(({ what }) => what === 'other'), differing = [...lines].sort((x, y) => isOther(y) - isOther(x)).flatMap(([pair, found]) => found.map(one => { const text = value => one.tie.kind === 'amount' ? money(value) : value; return [a.places[pair.a], b.places[pair.b], nameOf(a, pair.a), { says: column(one.tie) }, text(one.a), text(one.b), one.by === undefined ? '' : { n: one.by, unit: '' }] }))
  const title = list => `${isolate(list.title)} (${list.rows.length})`
  const about = [[say(X.sheets.about), ''], [say(SAY.listA), title(a)], [say(SAY.listB), title(b)], [say(X.made), made], ['', ''],
    [say(X.sheets.same), now.same.length], ...(ties.length ? [[say(X.people), lines.filter(([, found]) => found.length).length]] : []), [say(X.sheets.unsure), now.rows.length], [say(X.sheets.a), now.a.length], [say(X.sheets.b), now.b.length],
    ...(ties.length ? [['', ''], [say(X.tied), { says: ties.map(column).join(lang === 'ar' ? '، ' : ', ') }]] : []), ['', ''], [{ says: say(X.warn) }, '']]
  const memory = Object.entries(answers)
  return [
    { name: say(X.sheets.about), rows: about }, { name: say(X.sheets.same), rows: both(now.same, true) },
    ...(ties.length ? [{ name: say(X.sheets.differs), rows: [[say(X.rowA), say(X.rowB), nameHead, say(X.column), say(X.valueA), say(X.valueB), say(X.difference)], ...differing] }] : []),
    { name: say(X.sheets.unsure), rows: both(now.rows.flat(), false) }, { name: say(X.sheets.a), rows: only(a, now.a) }, { name: say(X.sheets.b), rows: only(b, now.b) },
    ...(twice.length ? [{ name: say(X.sheets.twice), rows: [[say(X.list), say(X.group), say(X.row), nameHead, say(SAY.roles.amount), say(X.note)], ...twice] }] : []),
    ...(memory.length ? [{ name: say(X.sheets.memory), hidden: true, rows: [[MEMORY_MARK, ''], ...memory] }] : [])]
}

/** Is this file a result of last month? Then { answers: { key: 'same' | 'different' } }, otherwise null. The sheets are those of openXlsx(). */
async function readMemory(sheets) {
  for (const sheet of sheets) if (sheet.hidden || MEMORY_NAMES.includes(sheet.name)) {
    let rows; try { ({ rows } = await sheet.read(true)) } catch { continue } // another hidden sheet may be damaged or too long
    if (rows[0]?.[0] !== MEMORY_MARK) continue
    return { answers: Object.fromEntries(rows.slice(1).filter(([key, answer]) => /^[0-9a-f]{16,64}$/i.test(key) && (answer === 'same' || answer === 'different')).map(([key, answer]) => [key, answer])) }
  }
  return null
}
