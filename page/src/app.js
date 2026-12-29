// The page. No name from a list is ever put into the page as HTML: every text goes in as text.
const $ = id => document.getElementById(id)
const ROLES = ['name', 'father', 'grandfather', 'family', 'name2', 'code', 'number', 'iban', 'amount', 'phone', 'date', 'email', 'town', 'other']
const NAMES = ['name', 'father', 'grandfather', 'family']
const KEYS = ['code', 'number', 'iban', 'email', 'phone'] // what can stand for a name, the best first
const PROOF = ['phone', 'number', 'iban', 'date', 'email']
const MOST = 20_000, STEP = 60, FEW = 25, SIDES = ['a', 'b']

const S = {
  lang: 'en', theme: '', kind: 'auto', a: null, b: null, example: '', columns: false, view: 'start', error: '',
  run: null, group: 'look', part: 'all', tie: '', shown: STEP, search: '', found: null, undo: [], used: [], toast: null, openDoubles: false, openTies: false,
  ties: [], differs: new Map(), before: {}, last: null, hands: [], unsaved: false, took: null, taken: new Set(),
  memo: 0, errorOf: [], // memo counts how often answers came in from a file or were taken back: then the result is old
}

// ---- small helpers

const say = (words, ...values) => { const w = words[S.lang]; return typeof w === 'function' ? w(...values) : w }
const num = n => n.toLocaleString('en-US', { maximumFractionDigits: 2 })
/** A name inside a sentence keeps its own direction: on the page these two signs become a <bdi>, in the Excel file they stay. */
const iso = text => '\u2068' + String(text).replace(/[\u2066-\u2069]/g, '') + '\u2069'
const rich = text => text.split(/(\u2068[^\u2068\u2069]*\u2069)/).filter(Boolean).map(part => part[0] === '\u2068' ? h('bdi', {}, part.slice(1, -1)) : part)
/** h('button.btn', { onclick }, 'text', child …) */
function h(what, props = {}, ...children) {
  const [tag, ...classes] = what.split('.'), e = document.createElement(tag)
  if (classes.length) e.className = classes.join(' ')
  for (const [key, value] of Object.entries(props)) {
    if (value === undefined || value === false || value === null) continue
    if (key.startsWith('on')) e.addEventListener(key.slice(2), value)
    else if (key === 'checked' || key === 'value' || key === 'selected') e[key] = value
    else e.setAttribute(key, value === true ? '' : value)
  }
  e.append(...children.flat(4).filter(child => child !== undefined && child !== null && child !== false && child !== '').flatMap(child => typeof child === 'string' && child.includes('\u2068') ? rich(child) : [child]))
  return e
}
const name = (text, tag = 'bdi') => h(tag, { dir: 'auto' }, text)
const pips = two => h(two ? 'span.pips.two' : 'span.pips', { 'aria-hidden': 'true' }, h('i'), two && h('i'))
function drawing(kind) { // the four groups as tiles: together, not yet, one half, the other half
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('viewBox', '0 0 52 26'); svg.setAttribute('aria-hidden', 'true')
  const half = (x, second, faint) => `<g transform="translate(${x} 1)" ${faint ? 'opacity=".28"' : ''}><rect width="23" height="24" rx="5" fill="${faint ? 'none' : '#fff'}" stroke="${faint ? 'currentColor' : '#0a3e45'}" stroke-width="1.4"/>`
    + (faint ? '' : second ? '<circle cx="8" cy="8" r="2.7" fill="#1f5fc4"/><circle cx="15" cy="16" r="2.7" fill="#1f5fc4"/>' : '<circle cx="11.5" cy="12" r="2.9" fill="#c8421c"/>') + '</g>'
  const flip = document.documentElement.dir === 'rtl' ? x => 29 - x : x => x
  const places = { same: [3, 26], look: [1, 28], a: [1, 28], b: [1, 28], brand: [3, 26] }[kind]
  svg.innerHTML = half(flip(places[0]), false, kind === 'b') + half(flip(places[1]), true, kind === 'a')
  return svg
}

// ---- memory: only fingerprints of pairs and yes or no

const MEMORY = 'bothlists.answers', SETTINGS = 'bothlists.settings'
const store = {
  works: true, on: true, answers: {},
  open() {
    try {
      const settings = JSON.parse(localStorage.getItem(SETTINGS) ?? '{}')
      this.on = settings.remember !== false; S.theme = settings.theme ?? ''; S.lang = settings.lang ?? document.documentElement.dataset.lang ?? (/^ar/i.test(navigator.language) ? 'ar' : 'en')
      this.answers = this.on ? JSON.parse(localStorage.getItem(MEMORY) ?? '{}') : {}
      if (!this.answers || typeof this.answers !== 'object' || Array.isArray(this.answers)) this.answers = {}
      localStorage.setItem(SETTINGS, JSON.stringify(settings))
    } catch { this.works = false; this.answers = {} }
  },
  save() {
    try {
      localStorage.setItem(SETTINGS, JSON.stringify({ remember: this.on, theme: S.theme, lang: S.lang }))
      if (this.on && this.count()) localStorage.setItem(MEMORY, JSON.stringify(this.answers)); else localStorage.removeItem(MEMORY)
    } catch { this.works = false }
  },
  count() { return Object.keys(this.answers).length },
  /** [[key, 1 or 0, or undefined to forget], …]. Saved once, however many there are. */
  put(all) { for (const [key, answer] of all) if (key) { if (answer === undefined) delete this.answers[key]; else this.answers[key] = answer } this.save() },
}

// ---- a list comes in

const latin = text => text.replace(/[\u0660-\u0669\u06f0-\u06f9]/g, digit => String(digit.charCodeAt(0) & 15))

async function makeList(title, sheets, chosen) {
  let at = chosen ?? -1, table
  if (at < 0) { // the sheet that was open when the file was saved, unless it holds hardly anything
    const open = sheets.map((sheet, i) => i).filter(i => !sheets[i].hidden).slice(0, 12), sizes = []
    for (const i of open.length ? open : [0]) sizes.push([i, (await sheets[i].read()).rows.length])
    const most = Math.max(...sizes.map(([, n]) => n))
    at = (sizes.find(([i, n]) => sheets[i].front && n > 1 && n * 2 >= most) ?? sizes.find(([, n]) => n === most))[0]
  }
  table = await sheets[at].read()
  if (!table.rows.length) throw new ListError('empty')
  return framed({ title, sheets, at, table, numbers: table.numbers ?? table.rows.map((_, i) => i + 1), hidden: table.hiddenRows, mended: table.mended, cut: table.cut, wide: table.wide })
}
/** Finds the headings and the entries. headings: true or false if the person said so. */
async function framed(list, headings) {
  const frame = frameOf(list.table.rows, headings)
  if (!frame.rows.length) throw new ListError('empty')
  if (frame.rows.length > MOST) throw new ListError('big')
  Object.assign(list, { headAt: frame.headAt, head: frame.head, rows: frame.rows, places: frame.places.map(i => list.numbers[i]), left: frame.left.length })
  list.skip = undefined
  list.roles = (await engine({ op: 'columns', rows: [list.head, ...list.rows.slice(0, 200)] })).roles
  const full = list.head.map((_, c) => c).filter(c => list.rows.some(row => row[c].trim()))
  if (full.length === 1 && !['name', ...KEYS].includes(list.roles[full[0]])) { // one column alone is what the person wants to compare
    const cells = list.rows.slice(0, 200).map(row => row[full[0]]).filter(cell => cell.trim())
    list.roles[full[0]] = cells.filter(cell => /\p{L}{2}/u.test(cell) && !/\p{N}/u.test(cell)).length * 2 > cells.length ? 'name' : 'code'
  }
  return list
}
/** The name that the person gave to a list, or an empty text. */
const own = side => { const call = S[side]?.call; return (typeof call === 'object' ? say(call) : call ?? '').trim() }
const listName = side => own(side) ? say(SAY.own, iso(own(side))) : say(side === 'a' ? SAY.inA : SAY.inB) // inside a sentence
const listTitle = side => own(side) ? iso(own(side)) : say(side === 'a' ? SAY.listA : SAY.listB) // above a list
const headOf = (list, c) => list.head[c] || say(SAY.column, c + 1)

const newest = { a: 0, b: 0 } // a slow file must not push out the one that was added after it
async function add(side, load) {
  const mine = ++newest[side], old = S[side]?.busy ? S.before[side] ?? null : S[side], had = isList(old) ? old : S.before[side]
  S[side] = { busy: true }; S.example = ''; S.error = ''; S.before[side] = had; draw()
  try {
    const list = await load(); if (mine !== newest[side]) return
    if (list) { list.call ??= had?.example ? '' : had?.call ?? ''; S[side] = list; if (isList(old) && old !== list && old.table !== list.table) tell('', () => { S[side] = old; draw() }, say(SAY.putBack, iso(titleOf(old)))) } else S[side] = isList(old) ? old : null
  } catch (error) {
    if (mine !== newest[side]) return
    S[side] = { error: error instanceof ListError ? error.trouble : (console.error(error), 'broken') }
  }
  draw(); $(`half-${side}`)?.querySelector('button')?.focus()
}
const addFile = (side, file) => add(side, async () => {
  const sheets = await sheetsOf(file)
  return await takeAnswers(sheets, file.name) ? null : makeList(file.name, sheets)
})
async function sheetsOf(file) {
  if (file.size > 30_000_000) throw new ListError('big')
  return openFile(new Uint8Array(await file.arrayBuffer()))
}
/** A file that this page saved brings its answers back. It is no list then. */
async function takeAnswers(sheets, file) {
  const memory = await readMemory(sheets); if (!memory) return false
  const before = { ...store.answers }, entries = Object.entries(memory.answers)
  for (const [key, answer] of entries) { store.answers[key] = answer === 'same' || answer === 1 || answer === true ? 1 : 0; S.taken.add(key) }
  store.save(); S.memo++; S.took = { count: entries.length, file, undo() { store.answers = before; for (const [key] of entries) S.taken.delete(key); store.save(); S.memo++; S.took = null; draw(); $('add-last')?.focus() } }
  listen(say(SAY.tookOver, num(entries.length), iso(file)))
  return true
}
async function addLast(file) {
  S.error = ''
  try { if (!await takeAnswers(await sheetsOf(file), file.name)) S.error = 'no-memory' } catch (error) { S.error = error instanceof ListError ? error.trouble : 'broken' }
  draw()
}
const addText = (side, text) => add(side, async () => makeList('', openText(text)))

// ---- the engine works in a worker, so the page stays free

let worker, waiting = new Map(), count = 0
async function engine(question) {
  worker ??= await startWorker()
  const id = ++count
  return new Promise((done, fail) => { waiting.set(id, { done, fail }); worker.postMessage({ id, question }) })
}
async function startWorker() {
  const packed = Uint8Array.from(atob($('engine').textContent.trim()), sign => sign.charCodeAt(0))
  const bytes = await new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
  const w = new Worker(URL.createObjectURL(new Blob([$('worker').textContent], { type: 'text/javascript' })))
  const all = error => { for (const { fail } of waiting.values()) fail(error); waiting.clear(); w.terminate(); worker = undefined }
  w.onmessage = ({ data }) => { const one = waiting.get(data.id); waiting.delete(data.id); if (data.error) all(new Error(data.error)); else one?.done(data.answer) }
  w.onerror = event => { event.preventDefault?.(); all(new Error(event.message || 'worker')) }
  w.postMessage({ wasm: bytes }, [bytes])
  return w
}
function stopWork() { worker?.terminate(); worker = undefined; waiting.clear(); S.view = 'start'; draw(); $('compare')?.focus() }

// ---- comparing

const isList = list => !!list?.rows
/** Lists without names are compared by a number that both have. Two different words for it, "ID" here and "invoice" there, are made one. */
function keyOf() {
  const of = side => KEYS.filter(role => S[side].roles.includes(role)), [a, b] = [of('a'), of('b')], both = a.find(role => b.includes(role))
  if (both || a.length !== 1 || b.length !== 1) return both
  for (const [side, [role]] of [['a', a], ['b', b]]) S[side].roles = S[side].roles.map(old => old === role ? 'code' : old)
  return 'code'
}
const named = () => SIDES.every(side => S[side].roles.includes('name'))
const sign = () => JSON.stringify([S.kind, ...SIDES.flatMap(side => [S[side]?.roles, [...S[side]?.skip ?? []]])])
const isFresh = () => !!S.run && S.run.of[0] === S.a && S.run.of[1] === S.b && S.run.sign === sign() && S.run.memo === S.memo
/** One name in thousands of rows of both lists is a wrong column, and comparing each row with each would take minutes. */
function tooOften() {
  const most = SIDES.map(side => {
    const { rows, roles } = S[side], use = roles.map((role, c) => c).filter(c => NAMES.includes(roles[c])), times = new Map(); let top = ['', 0]
    for (const row of rows) { const text = plain(use.map(c => row[c]).join(' ')), n = (times.get(text) ?? 0) + 1; times.set(text, n); if (text && n > top[1]) top = [use.map(c => row[c].trim()).filter(Boolean).join(' '), n] }
    return top
  })
  return most[0][1] * most[1][1] > 2_000_000 ? most.sort((x, y) => y[1] - x[1])[0] : null
}

async function compare() {
  if (!isList(S.a) || !isList(S.b)) { S.error = 'first'; draw(); $('half-' + (isList(S.a) ? 'b' : 'a')).querySelector('button')?.focus(); return }
  const key = S.kind === 'code' || !named() ? keyOf() : ''
  if (key === undefined) { S.error = S.kind === 'code' || !SIDES.some(side => S[side].roles.includes('name')) ? 'no-key' : 'no-name'; S.columns = true; draw(); $('columns')?.scrollIntoView({ block: 'nearest' }); return }
  const often = key === '' && tooOften(); if (often) { S.error = 'one-name'; S.errorOf = [num(often[1]), iso(often[0])]; S.columns = true; draw(); return }
  S.error = ''; S.view = 'work'; S.toast = null; draw(); scrollTo(0, 0)
  const ask = { op: 'lists', kind: S.kind, decided: Object.fromEntries(Object.entries(store.answers).map(([key, yes]) => [key, yes ? 'same' : 'different'])) }
  for (const side of SIDES) ask[side] = { rows: [S[side].head, ...S[side].rows], roles: S[side].roles }
  let run
  try {
    run = await engine(ask); if (run.error) throw new Error(run.error)
    if (S.view !== 'work') return // stopped
    prepare(run, key)
    S.ties = S.run && S.run.of[0] === S.a && S.run.of[1] === S.b && S.run.sign === run.sign ? S.ties : tie(S.a, S.b).filter(({ a, b }) => !run.key || a !== S.a.roles.indexOf(run.key) && b !== S.b.roles.indexOf(run.key)) // the number itself is equal
    S.run = run; S.differs = new Map(); useHands(); sort(); await findDiffers()
  } catch (error) { console.error(error); if (S.view === 'work') { S.error = 'engine'; S.view = 'start'; S.run = null; draw() } return }
  if (S.view !== 'work') return
  S.undo = []; S.used = run.used; S.view = 'result'; S.shown = STEP; S.search = ''; S.found = null; S.tie = ''; S.openTies = false
  sort(); const least = Math.min(S.a.rows.length, S.b.rows.length); run.nothing = least >= 5 && (S.now.same.length + S.now.rows.length) * 20 < least
  const asks = S.now.questions.length || S.now.unsure.length; S.part = !asks && S.now.differs.length ? 'differs' : 'all'; S.group = asks ? 'look' : 'same'
  draw(); $('title')?.focus({ preventScroll: true }); announce()
  if (matchMedia('(max-width: 47.5em)').matches && S.now.questions.length) $('quest')?.scrollIntoView() // on a phone the question is what counts
}
/** The answer of the engine, with every row that fits a question as its own pair. */
function prepare(run, key) {
  run.of = [S.a, S.b]; run.sign = sign(); run.memo = S.memo; run.key = run.kind === 'code' ? run.by?.role ?? key : ''; run.more = new Map()
  const known = new Set(run.pairs.map(pair => `${pair.a} ${pair.b}`))
  for (const pair of [...run.pairs]) {
    if (pair.more_fits) run.more.set(pair.a - 1, Math.max(pair.more_fits, run.more.get(pair.a - 1) ?? 0))
    for (const fit of pair.fits ?? []) {
      const at = `${pair.a} ${fit.b}`; if (known.has(at) || fit.answer === 'different') continue
      known.add(at); run.pairs.push({ ...fit, a: pair.a, answer: 'ask', later: pair.later })
    }
    delete pair.fits
  }
  run.pairs.forEach((pair, at) => {
    pair.a--; pair.b--; pair.at = at
    pair.state = pair.answer === 'same' ? 'same' : pair.later ? 'later' : 'ask'
    pair.by = pair.facts.some(fact => fact.code === 'decided') ? 'you' : 'page'
  })
}

// ---- matching by hand

const rowText = (side, i) => JSON.stringify(S[side].rows[i])
/** Does no other row of the list have this name and number? Only then can an answer be kept: a code cannot say which of two namesakes was meant. */
function alone(side, i) {
  const { roles, rows } = S[side], text = row => [...NAMES, 'phone', 'number', S.run.key].map(role => plain(row[roles.indexOf(role)] ?? '')).join('|'), mine = text(rows[i])
  return rows.filter(row => text(row) === mine).length === 1
}
/** After comparing again the pairs that were made by hand are put together again. The engine does not know them. */
function useHands() {
  const hands = S.hands.filter(({ pair }) => pair.state === 'same'); S.hands = []
  if (!hands.length) return
  const find = side => { const at = new Map(); S[side].rows.forEach((_, i) => at.set(rowText(side, i), i)); return at }, [a, b] = [find('a'), find('b')]
  for (const { texts, pair } of hands) if (a.has(texts[0]) && b.has(texts[1]) && store.answers[pair.key] !== 0) { const made = pairOf(a.get(texts[0]), b.get(texts[1]), pair.key); made.state = 'same'; made.by = 'you'; S.hands.push({ texts, pair: made }) }
}
function pairOf(a, b, key = '') {
  const known = S.run.pairs.find(pair => pair.a === a && pair.b === b); if (known) return known
  const pair = { a, b, at: S.run.pairs.length, answer: 'hand', score: 1, facts: [], en: SAY.byHand.en, ar: SAY.byHand.ar, key, state: 'no', by: 'page' }
  S.run.pairs.push(pair); return pair
}
async function matchByHand(side, i, other) {
  const [a, b] = side === 'a' ? [i, other] : [other, i], pair = pairOf(a, b), half = (side, i) => ({ row: S[side].rows[i], roles: S[side].roles })
  if (!pair.key && alone('a', a) && alone('b', b)) pair.key = (await engine({ op: 'key', a: half('a', a), b: half('b', b) })).key ?? ''
  S.hands.push({ texts: [rowText('a', a), rowText('b', b)], pair }); decide([pair], 'same'); tell(say(SAY.handDone), undo)
}

// ---- what differs

/** Looks at the pairs that are the same and were not looked at yet. Says whether something new was found. */
async function findDiffers() {
  const { run, ties } = S, fresh = pair => pair.state === 'same' && pair.tied !== ties
  const found = await differsOf(run.pairs, S.a, S.b, ties, engine, fresh)
  if (S.run !== run || S.ties !== ties) return false
  for (const pair of run.pairs) if (fresh(pair)) { pair.tied = ties; S.differs.delete(pair.at) }
  for (const [at, differs] of found) S.differs.set(at, differs)
  return found.size > 0
}
/** Two columns that the person put together: amounts, dates or texts? */
function tieOf(a, b) {
  const all = test => [[S.a, a], [S.b, b]].every(([list, c]) => { const cells = list.rows.map(row => row[c]).filter(cell => cell.trim()); return cells.length && cells.filter(test).length > cells.length * .9 })
  return { a, b, kind: ['iban', 'phone', 'number', 'code', 'email', 'town'].find(role => S.a.roles[a] === role && S.b.roles[b] === role) ?? (all(cell => readDates(cell).size) ? 'date' : all(readAmount) ? 'amount' : 'text') }
}
async function changeTie(a, b) {
  const was = S.ties, set = async ties => { S.ties = ties; S.differs = new Map(); S.tie = ''; await findDiffers(); sort(); draw() }
  await set([...was.filter(tie => tie.a !== a && tie.b !== b), ...(b < 0 ? [] : [tieOf(a, b)])].sort((x, y) => x.a - y.a))
}

/** Puts every row into its group again. Runs after each answer: about 10 ms for 10,000 rows. */
function sort() {
  const { pairs } = S.run, takenA = new Set(), takenB = new Set(), same = []
  for (const pair of pairs) if (pair.state === 'same') { same.push(pair); takenA.add(pair.a); takenB.add(pair.b) }
  const open = pairs.filter(pair => ['ask', 'later', 'skip'].includes(pair.state) && !takenA.has(pair.a) && !takenB.has(pair.b))
  const byRow = new Map(); for (const pair of open) (byRow.get(pair.a) ?? byRow.set(pair.a, []).get(pair.a)).push(pair)
  const rows = [...byRow.values()].map(options => options.sort((x, y) => y.score - x.score)).sort((x, y) => y[0].score - x[0].score)
  const questions = rows.filter(options => options.some(pair => pair.state === 'ask')).map(options => options.filter(pair => pair.state !== 'skip'))
  const openA = new Set(open.map(pair => pair.a)), openB = new Set(open.map(pair => pair.b))
  const only = (list, taken, asked) => list.rows.map((_, i) => i).filter(i => !taken.has(i) && !asked.has(i))
  same.sort((x, y) => x.a - y.a)
  const other = pair => S.differs.get(pair.at).some(({ what }) => what === 'other') // another amount counts more than an empty cell
  const differs = same.filter(pair => S.differs.get(pair.at)?.length).sort((x, y) => other(y) - other(x))
  S.now = { same, differs, questions, unsure: rows.filter(options => options.every(pair => pair.state !== 'ask')), rows, a: only(S.a, takenA, openA), b: only(S.b, takenB, openB) }
}

const kindOf = () => S.run.kind in SAY.ask ? S.run.kind : 'person'
/** 'same' for the row at this place on the tile, 'no' for all rows on it, 'skip' leaves them open. */
function answer(state, place = 0) {
  const options = S.now.questions[0]; if (!options || S.moving || state === 'same' && !options[place]) return
  const tile = document.querySelector('.quest .tile')
  const go = () => { S.moving = false; decide(state === 'same' ? [options[place]] : options, state); announce() }
  if (state === 'skip' || !tile || matchMedia('(prefers-reduced-motion: reduce)').matches) return go()
  S.moving = true; tile.classList.add(state === 'same' ? 'yes' : 'no'); setTimeout(go, 230)
}
function decide(pairs, state) {
  S.undo.push({ pairs: pairs.map(pair => ({ pair, state: pair.state, by: pair.by, known: store.answers[pair.key] })), unsaved: S.unsaved })
  for (const pair of pairs) {
    pair.state = state; if (state !== 'skip') pair.by = 'you'
    if (state === 'same' && !pair.key && !S.hands.some(hand => hand.pair === pair)) S.hands.push({ texts: [rowText('a', pair.a), rowText('b', pair.b)], pair }) // no code can stand for it, so it is kept as long as the page is open
  }
  if (state !== 'skip') store.put(pairs.map(pair => [pair.key, state === 'same' ? 1 : 0]))
  S.unsaved = true; S.toast = null; sort(); draw()
  if (state === 'same') findDiffers().then(some => { if (some && S.view === 'result') { sort(); draw() } })
}
function undo() {
  const last = S.undo.at(-1); if (!last || S.moving || S.view !== 'result') return
  S.undo.pop(); for (const { pair, state, by } of last.pairs) { pair.state = state; pair.by = by } store.put(last.pairs.map(({ pair, known }) => [pair.key, known]))
  S.unsaved = last.unsaved; S.toast = null; sort(); draw(); announce()
}
function askMore() {
  for (const options of S.now.unsure.filter(options => options.some(pair => pair.state === 'later')).slice(0, FEW)) for (const pair of options) if (pair.state === 'later') pair.state = 'ask'
  sort(); draw(); announce()
}
const QUIET = new Set(['names_agree', 'missing', 'short', 'spelling', 'order', 'joined', 'common', 'amount_same', 'town_same', 'by_column'])
/** Many doubts with one reason get one button: a whole column that lost its zeros (0045, 45) or letters (INV-0045, 45), or lists where one has no father's names. Rows that fit twice are still asked. */
function alike() {
  const times = new Map(); for (const options of S.now.rows) for (const { b } of options) times.set(b, (times.get(b) ?? 0) + 1)
  const single = S.now.rows.filter(options => options.length === 1 && !S.run.more.has(options[0].a)).map(([pair]) => pair).filter(({ b }) => times.get(b) === 1), has = (pair, code) => pair.facts.some(fact => fact.code === code)
  if (S.run.key) return { id: 'all-zeros', words: SAY.allZeros, pairs: single.filter(pair => has(pair, 'code_zeros') || has(pair, 'code_bare') && !has(pair, 'amount_other')) }
  return { id: 'all-fathers', words: SAY.allFathers, pairs: S.run.kind === 'person' ? single.filter(({ facts }) => facts.some(({ code }) => code === 'missing') && facts.every(({ code, place }) => QUIET.has(code) && (code !== 'missing' || ['father', 'grandfather', 'middle'].includes(place)))) : [] }
}
/** Answers can be thrown away, but one click brings them back. */
async function throwAway(keys, text, again) {
  const before = { ...store.answers }, { hands } = S; for (const key of keys) delete store.answers[key]
  if (again) S.hands = []
  store.save(); if (again) await compare(); else { S.used = []; draw() }
  tell(text, async () => { store.answers = before; S.hands = hands; store.save(); if (again) await compare(); else draw() })
}
const askAgain = () => throwAway([...S.used, ...S.hands.map(({ pair }) => pair.key)], say(SAY.againDone), true)

// ---- short news: at the foot of the page, and for people who listen

let newsTimer
function tell(text, back, label) {
  S.toast = { text, back, label }; draw(); listen(text); clearTimeout(newsTimer)
  newsTimer = setTimeout(() => { S.toast = null; document.querySelector('.toast')?.remove() }, back ? 20_000 : 9_000)
}
const listen = text => { $('news').textContent = text.replace(/[\u2068\u2069]/g, '') }
function announce() {
  if (S.view !== 'result' || S.group !== 'look') return
  const options = S.now.questions[0], kind = kindOf()
  listen(!options ? waiting_() ? say(SAY.stillOpen, num(waiting_())) : say(SAY.done) : [say(options.length > 1 ? SAY.which[kind] : SAY.ask[kind]), nameAt('a', options[0].a) + '.', ...options.map((pair, k) => `${options.length > 1 ? k + 1 + '. ' : ''}${nameAt('b', pair.b)}. ${reason(pair)}`)].join(' '))
}

function example(kind) {
  const make = side => framed({ example: EXAMPLE[kind][side].name, call: EXAMPLE[kind][side].call, title: '', sheets: [], at: 0, table: { rows: EXAMPLE[kind][side].rows }, numbers: EXAMPLE[kind][side].rows.map((_, i) => i + 1), hidden: 0, mended: 0 })
  return Promise.all([make('a'), make('b')]).then(([a, b]) => { S.a = a; S.b = b; S.kind = 'auto'; S.example = kind; S.columns = false; return compare() })
    .catch(error => { console.error(error); S.error = 'browser'; draw() })
}
function ownLists() { S.view = 'start'; S.run = null; S.a = S.b = null; S.before = {}; S.example = ''; S.hands = []; S.unsaved = false; S.kind = 'auto'; S.columns = false; draw(); $('choose-a')?.focus() }

// ---- drawing: every change draws the page again

function draw() {
  const root = document.documentElement, focus = document.activeElement?.id, at = document.activeElement?.selectionStart
  if (S.view !== 'start' || S.naming && $('call-' + S.naming) && focus !== 'call-' + S.naming) S.naming = '' // the field for its name closes when the person goes on
  root.lang = S.lang; root.dir = S.lang === 'ar' ? 'rtl' : 'ltr'
  root.dataset.theme = S.theme || (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')
  document.title = `${say(SAY.title)} · ${say(NAME)}`
  const view = { start: drawStart, work: drawWork, result: drawResult }[S.view]()
  $('app').replaceChildren(h('main', {}, h('div.table', {}, h('div.wrap', {}, drawBar(), view.top)), view.below && h('div.wrap.below', {}, view.below)), h('div.wrap', {}, S.view !== 'work' && [S.view === 'result' ? [drawMemory(), drawTrust()] : [drawTrust(), drawMemory()], h('footer', {}, say(SAY.foot))]))
  if (S.toast) $('app').append(h('div.toast', {}, S.toast.text && h('span', {}, S.toast.text), S.toast.back && h('button.link', { id: 'toast-back', onclick: () => { const { back } = S.toast; S.toast = null; back() } }, S.toast.label ?? say(SAY.undoShort))))
  // the focus stays where it was. If its button is gone, it goes to the next thing to do
  const next = !focus ? null : $(focus) ?? (S.view === 'result' ? ['pick-0', 'yes', 'more', 'save'].map($).find(Boolean) : null)
  if (next && document.activeElement !== next) { next.focus({ preventScroll: true }); if (next.id === focus && at !== null && at !== undefined && next.setSelectionRange) try { next.setSelectionRange(at, at) } catch {} }
}
function drawBar() {
  const dark = document.documentElement.dataset.theme === 'dark'
  return h('header.bar', {},
    h('button.brand', { onclick: () => { if (S.example) ownLists(); else { S.view = 'start'; draw() } }, id: 'brand' }, drawing('brand'), say(NAME)),
    h('button.quiet', { id: 'theme', onclick: () => { S.theme = dark ? 'light' : 'dark'; store.save(); draw() } }, say(dark ? SAY.light : SAY.dark)),
    h('button.quiet', { id: 'language', lang: S.lang === 'ar' ? 'en' : 'ar', onclick: () => { S.lang = S.lang === 'ar' ? 'en' : 'ar'; S.toast = null; store.save(); draw() } }, SAY.language[S.lang]))
}
const titleOf = list => list.example ? say(list.example) : (list.title || say(SAY.pasted)) + (list.sheets.length > 1 ? ` · ${list.sheets[list.at].name}` : '')
const fileButton = (id, take) => h('input.sr', { type: 'file', id, tabindex: '-1', 'aria-hidden': 'true', accept: '.xlsx,.xlsm,.csv,.tsv,.txt,.xls', onchange: event => event.target.files[0] && take(event.target.files[0]) })
/** A date is a birth date only where people are compared. */
const roleName = (list, role) => say(role === 'date' && !list.roles.includes('name') ? SAY.day : SAY.roles[role])
const listed = texts => texts.join(S.lang === 'ar' ? '، ' : ', ')

function drawHalf(side) {
  const list = S[side], second = side === 'b', take = file => addFile(side, file), old = S.before[side], other = S[second ? 'a' : 'b']
  const input = fileButton('file-' + side, take)
  const back = !list?.busy && old && !old.example && h('button.link', { id: 'back-' + side, onclick: () => { S[side] = old; draw(); $('compare')?.focus() } }, say(SAY.putBack, iso(titleOf(old))))
  let inside
  if (list?.busy) inside = h('p.note', { role: 'status' }, say(SAY.reading))
  else if (list?.paste) inside = [
    h('label', { for: 'text-' + side }, say(SAY.pasteHere)), h('textarea', { id: 'text-' + side, dir: 'auto', rows: 6, spellcheck: 'false', value: list.text ?? '', oninput: event => { list.text = event.target.value } }),
    h('div.act', {}, h('button.btn.dark', { id: 'use-' + side, onclick: () => addText(side, $('text-' + side).value) }, say(SAY.useThese)), h('button.link', { onclick: () => { S[side] = null; draw(); $('paste-' + side).focus() } }, say(SAY.cancel)))]
  else if (isList(list)) {
    const used = ROLES.filter(role => !['other', 'amount'].includes(role) && list.roles.includes(role) && (!isList(other) || NAMES.includes(role) || role === 'name2' || other.roles.includes(role))), at = ['name', ...KEYS].map(role => list.roles.indexOf(role)).find(c => c >= 0) ?? -1
    inside = [
      h('p.file', {}, name(titleOf(list))), h('p.note', {}, say(SAY.rows, num(list.rows.length)), used.length > 0 && [' · ', say(SAY.compares), S.lang === 'ar' ? ' ' : ': ', listed(used.map(role => roleName(list, role)))]),
      at >= 0 && h('ul.names', {}, list.rows.filter(row => row[at].trim()).slice(0, 3).map(row => h('li', { dir: 'auto' }, row[at]))),
      list.hidden > 0 && h('p.note', {}, say(SAY.hidden, num(list.hidden)), ' ', h('button.link', { onclick: () => add(side, async () => { const all = await list.sheets[list.at].read(true); return framed({ ...list, table: all, numbers: all.numbers, hidden: 0 }) }) }, say(SAY.takeHidden))),
      list.left > 0 && h('p.note', {}, say(SAY.leftOut, num(list.left))),
      list.mended > 0 && h('p.note', {}, say(SAY.mended, num(list.mended))),
      list.wide && h('p.note', {}, say(SAY.wide)), list.cut > 0 && h('p.note', {}, say(SAY.cut, num(list.cut))),
      list.sheets.length > 1 && h('label.note', {}, say(SAY.sheet), ' ', h('select', { id: 'sheet-' + side, onchange: event => add(side, () => makeList(list.title, list.sheets, +event.target.value)) }, list.sheets.map((sheet, i) => h('option', { value: i, selected: i === list.at }, sheet.name)))),
      h('div.act', {}, h('button.btn', { id: 'choose-' + side, onclick: () => { if (S.example) return ownLists(); S.before[side] = list; S[side] = null; draw(); $('choose-' + side).focus() } }, say(SAY.otherList)))]
  } else inside = [
    h('p.note', {}, say(second ? SAY.forB : SAY.forA)), list?.error && h('p.error', { role: 'alert' }, say(SAY.errors[list.error] ?? SAY.errors.broken)),
    h('div.act', {}, h('button.btn', { id: 'choose-' + side, onclick: () => input.click() }, say(SAY.choose)), h('button.btn', { id: 'paste-' + side, onclick: () => { S[side] = { paste: true }; draw(); $('text-' + side).focus() } }, say(SAY.paste))),
    isList(other) && other.sheets.length > 1 && h('button.link', { id: 'sheet-of-' + side, onclick: () => add(side, () => makeList(other.title, other.sheets, nextSheet(other))) }, say(SAY.otherSheet)),
    back, h('p.note.drop', { id: 'drop-' + side }, say(SAY.drop)), h(second ? 'div.eyes.two' : 'div.eyes', { 'aria-hidden': 'true' }, h('i'), second && h('i'))]
  const half = h('div.half', {
    id: 'half-' + side, role: 'group', 'aria-label': say(second ? SAY.listB : SAY.listA),
    ondragover: event => { event.preventDefault(); half.classList.add('over') }, ondragleave: event => { if (!half.contains(event.relatedTarget)) half.classList.remove('over') },
    ondrop: event => { event.preventDefault(); event.stopPropagation(); half.classList.remove('over'); const { files } = event.dataTransfer; if (files.length > 1) { addFile('a', files[0]); addFile('b', files[1]) } else if (files.length) take(files[0]); else { const text = event.dataTransfer.getData('text/plain'); if (text) addText(side, text) } },
  }, drawTag(side), inside, input)
  return half
}
/** The sheet after this one that is not hidden, or the first. */
const nextSheet = list => { const seen = list.sheets.map((_, i) => i).filter(i => i !== list.at && !list.sheets[i].hidden); return seen.find(i => i > list.at) ?? seen[0] ?? list.at }
function drawTag(side) {
  const second = side === 'b', list = S[side]
  if (S.naming === side && isList(list)) return h('div.tag', {}, pips(second), h('input.call', {
    id: 'call-' + side, value: own(side), maxlength: 24, dir: 'auto', autocomplete: 'off', placeholder: say(second ? SAY.likeB : SAY.likeA), 'aria-label': say(SAY.itsName),
    oninput: event => { list.call = event.target.value }, onkeydown: event => { if (event.key === 'Enter' || event.key === 'Escape') { S.naming = ''; draw(); $('name-' + side)?.focus() } },
  }))
  return h('div.tag', {}, pips(second), h('span', {}, listTitle(side)), isList(list) && h('button.link', { id: 'name-' + side, onclick: () => { S.naming = side; draw(); const field = $('call-' + side); field.focus(); field.select() } }, say(own(side) ? SAY.rename : SAY.giveName)))
}

function drawStart() {
  const ready = isList(S.a) && isList(S.b), loaded = isList(S.a) || isList(S.b), done = ready && isFresh()
  const proof = ready && !done && S.kind !== 'company' && S.kind !== 'code' && named() && !SIDES.every(side => PROOF.some(role => S[side].roles.includes(role)))
  return { top: h('div.start-view', {},
    h('h1', { id: 'title', tabindex: '-1' }, say(SAY.title)), h('p.lead', {}, say(SAY.lead)),
    h('div.tile.start', {}, drawHalf('a'), drawHalf('b')),
    proof && h('p.hint', {}, say(SAY.proof)),
    loaded && [
      h('div.kind', { role: 'radiogroup', 'aria-label': say(SAY.kind) }, h('span', {}, say(SAY.kind)), h('div.seg', {}, Object.keys(SAY.kinds).map(kind =>
        h('label', {}, h('input.sr', { type: 'radio', name: 'kind', id: 'kind-' + kind, checked: S.kind === kind, onchange: () => { S.kind = kind; S.error = ''; draw() } }), h('span', {}, say(SAY.kinds[kind]))))),
      h('button.link', { id: 'open-columns', 'aria-expanded': String(S.columns), onclick: () => { S.columns = !S.columns; draw() } }, say(S.columns ? SAY.columnsClose : SAY.columns))),
      S.columns && drawColumns()],
    S.error && S.error !== 'first' && h('p.alarm', { role: 'alert' }, say(SAY.errors[S.error], ...S.errorOf)),
    h('div.go', {},
      loaded && h('button.btn.main', { id: 'compare', 'aria-disabled': String(!ready), onclick: () => { if (!done) return compare(); S.view = 'result'; draw(); $('title')?.focus() } }, say(done ? SAY.toResult : ready ? SAY.compare : SAY.first)),
      !loaded && [h('button.btn.main', { id: 'example', onclick: () => example('person') }, say(SAY.example)), h('button.link', { id: 'example-c', onclick: () => example('company') }, say(SAY.exampleC)), h('button.link', { id: 'example-n', onclick: () => example('code') }, say(SAY.exampleN))]),
    (loaded && !done || S.took) && drawLast(),
    h('p.private', {}, lock(), h('span', {}, say(SAY.private)))) }
}
/** Last month's result file as memory. */
function drawLast() {
  if (S.took) return h('p.last', {}, say(SAY.tookOver, num(S.took.count), iso(S.took.file)), ' ', h('button.link', { id: 'undo-last', onclick: S.took.undo }, say(SAY.undoShort)))
  const input = fileButton('file-last', addLast)
  return h('p.last', {}, say(SAY.lastMonth), ' ', h('button.link', { id: 'add-last', onclick: () => input.click() }, say(SAY.addLast)), input)
}
function lock() {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); svg.setAttribute('viewBox', '0 0 20 20'); svg.setAttribute('aria-hidden', 'true')
  svg.innerHTML = '<rect x="3" y="9" width="14" height="9" rx="2.5" fill="currentColor"/><path d="M6 9V6.5a4 4 0 0 1 8 0V9" fill="none" stroke="currentColor" stroke-width="2"/>'
  return svg
}
/** Two examples of a column. Where the place is narrow, each has a line of its own. */
const two = (list, c) => h('span.samples', {}, list.rows.map(row => row[c].trim()).filter(Boolean).slice(0, 2).map(value))
function drawColumns() {
  const one = side => {
    const list = S[side]; if (!isList(list)) return null
    const change = (c, role) => { list.roles = list.roles.map((old, i) => i === c ? role : old === role && role !== 'other' && role !== 'amount' ? 'other' : old); list.skip = new Set(list.skip); if (role === 'other') list.skip.add(c); else list.skip.delete(c); S.error = ''; draw() }
    return h('div', {}, h('h3', {}, pips(side === 'b'), ' ', name(titleOf(list))),
      !list.example && h('label.check', {}, h('input', { type: 'checkbox', id: 'head-' + side, checked: list.headAt >= 0, onchange: event => add(side, () => framed({ ...list }, event.target.checked)) }), say(SAY.headings)),
      list.head.map((_, c) => h('div.col', {}, h('div', {}, h('b', { dir: 'auto', id: `col-${side}-${c}` }, headOf(list, c)), two(list, c)),
        h('select', { id: `role-${side}-${c}`, 'aria-labelledby': `col-${side}-${c}`, onchange: event => change(c, event.target.value) }, ROLES.map(role => h('option', { value: role, selected: list.roles[c] === role }, roleName(list, role)))))))
  }
  return h('section.settle', { id: 'columns' }, h('h2', {}, say(SAY.columnsLead)), h('div.cols', {}, one('a'), one('b')))
}
function drawWork() {
  return { top: h('div.work', {}, h('div.pair', { 'aria-hidden': 'true', dir: 'ltr' }, h('i'), h('i')), h('p', { role: 'status' }, say(SAY.working, num(S.a.rows.length), num(S.b.rows.length))), h('button.quiet', { id: 'stop', onclick: stopWork }, say(SAY.stop))) }
}

// ---- the result

/** What a row is called: its name, or in lists without names its number. */
function nameAt(side, i) {
  const list = S[side], row = list.rows[i], of = role => (row[list.roles.indexOf(role)] ?? '').trim()
  return (S.run?.key ? of(S.run.key) : NAMES.map(of).filter(Boolean).join(' ') || of('name2')) || '–'
}
const POINTS = new Set(['maybe', 'missing', 'gap', 'last_names', 'no_translation', 'initial', 'cut', 'word_missing', 'letters', 'typo', 'different', 'lookalike', 'suffix', 'form', 'activity_missing', 'branch_missing', 'number_missing', 'partners'])
/** The words that the doubt is about are marked in the name, in a number the signs that differ. */
function marked(side, pair) {
  const text = nameAt(side, pair[side])
  if (S.run.key) {
    if (pair.state === 'same' || !pair.facts.length) return text
    const signs = text => [...latin(text).toUpperCase()].map((sign, at) => ({ sign, at })).filter(({ sign }) => /[\p{L}\p{N}]/u.test(sign)) // a hyphen or a space makes no other number
    const mine = signs(text), other = signs(nameAt(side === 'a' ? 'b' : 'a', pair[side === 'a' ? 'b' : 'a'])), least = Math.min(mine.length, other.length); let from = 0, to = 0
    while (from < least && mine[from].sign === other[from].sign) from++
    while (to < least - from && mine.at(-1 - to).sign === other.at(-1 - to).sign) to++
    if (from + to >= mine.length) return text
    const [start, end] = [mine[from].at, mine.at(-1 - to).at + 1]
    return [text.slice(0, start), h('mark', {}, text.slice(start, end)), text.slice(end)]
  }
  const words = pair.facts.filter(fact => POINTS.has(fact.code)).flatMap(fact => [fact.a, fact.b]).filter(word => word && word.length > 1 && text.includes(word)).sort((x, y) => y.length - x.length)
  const parts = []; let rest = text
  while (rest) {
    const [at, word] = words.map(word => [rest.indexOf(word), word]).filter(([at]) => at >= 0).sort((x, y) => x[0] - y[0])[0] ?? [-1]
    if (at < 0) { parts.push(rest); break }
    parts.push(rest.slice(0, at), h('mark', {}, word)); rest = rest.slice(at + word.length)
  }
  return parts
}
/** The sentence of the engine: every name in it with its own direction, and the lists called as the person calls them. */
function reason(pair, isChoice = false) {
  const { lang } = S, bare = text => text.replace(/[\u2066-\u2069]/g, ''), whole = bare(pair[lang]), low = whole.toLowerCase()
  const parts = pair.facts.map(fact => ({ fact, text: bare(fact[lang]) })).map(part => ({ ...part, at: low.indexOf(part.text.toLowerCase()) })).filter(({ at, text }) => text && at >= 0).sort((x, y) => x.at - y.at)
  if (parts.reduce((sum, { text }) => sum + text.length, 0) < whole.length * .6) return whole // not made of these facts: as it is
  const telling = isChoice && parts.filter(({ fact }) => !['twice', 'others_fit'].includes(fact.code)) // on a tile with several rows everybody sees that several fit
  const said = (telling.length ? telling : parts).map(({ fact, text }) => inOwnWords(text, [fact.a, fact.b]))
  const sentence = said.join(lang === 'ar' ? '، و' : '; ') + '.'
  return sentence[0].toUpperCase() + sentence.slice(1)
}
function inOwnWords(text, names) {
  const words = [...new Set(names)].filter(word => word && !/^\d+$/.test(word)).map(word => word.replace(/[\u2066-\u2069]/g, '')).sort((x, y) => y.length - x.length)
  let parts = [text]
  for (const word of words) parts = parts.flatMap(part => {
    if (part[0] === '\u2068') return [part]
    const whole = part.split(new RegExp(`(?<![\\p{L}\\p{N}])${word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![\\p{L}\\p{N}])`, 'u')), cut = whole.length > 1 ? whole : part.split(word)
    return cut.flatMap((piece, i) => i ? [iso(word), piece] : [piece])
  })
  return parts.map(part => part[0] === '\u2068' ? part : SIDES.reduce((text, side) => own(side) ? text.replaceAll(say(side === 'a' ? SAY.inA : SAY.inB), listName(side)) : text, part)).join('')
}
const isNumber = text => /^[\d+\s().,/٠-٩-]+$/.test(text)
const value = text => h('bdi', { dir: isNumber(text) ? 'ltr' : 'auto' }, text)
const extras = (side, i) => { const list = S[side]; return list.head.map((_, c) => [c, list.rows[i][c].trim()]).filter(([c, text]) => text && !NAMES.includes(list.roles[c]) && list.roles[c] !== S.run.key).sort(([x], [y]) => (list.roles[x] === 'other') - (list.roles[y] === 'other')) }
const tagOf = (side, i) => h('div.tag.little', {}, pips(side === 'b'), h('span', {}, listTitle(side)), i >= 0 && h('span.note', {}, say(SAY.row, num(S[side].places[i]))))
function drawSide(side, pair, mark = true) {
  const cells = extras(side, pair[side]).slice(0, 5)
  return h('div.half', {}, tagOf(side, pair[side]),
    h('p.who', { dir: 'auto' }, mark ? marked(side, pair) : nameAt(side, pair[side])),
    cells.length > 0 && h('dl.cells', {}, cells.map(([c, text]) => [h('dt', {}, name(headOf(S[side], c))), h('dd', {}, value(text))])))
}
/** The cells of a row that speak for themselves. The others come with their heading. */
const known = (side, i) => { const all = extras(side, i), sure = all.filter(([c]) => S[side].roles[c] !== 'other'); return sure.length ? sure.slice(0, 4).map(([, text]) => value(text)) : all.slice(0, 3).map(([c, text]) => [name(headOf(S[side], c)), ' ', value(text)]) }
/** Several rows of list B fit: all of them stand on one tile, and each one is a button. */
const drawChoices = options => h('div.half.choices', {}, tagOf('b', -1), options.map((pair, k) => h('button.choice', { id: 'pick-' + k, onclick: () => answer('same', k) }, k < 8 && h('kbd', {}, k + 1),
  h('span', {}, h('b', { dir: 'auto' }, marked('b', pair)), h('small', {}, [say(SAY.row, num(S.b.places[pair.b])), ...known('b', pair.b)].map((part, i) => [i > 0 && ' · ', part])), h('small', {}, reason(pair, true))))))
const waiting_ = () => S.now.unsure.filter(options => options.some(pair => pair.state === 'later')).length

function drawResult() {
  const { now } = S, kind = kindOf()
  const unsure = now.unsure.length, counts = { same: now.same.length, look: now.questions.length || unsure, a: now.a.length, b: now.b.length }
  const title = group => group === 'same' ? say(SAY.groups.same) : group === 'look' ? say(!now.questions.length && unsure ? SAY.notSure : SAY.groups.look) : say(SAY.only, listName(group))
  const small = { look: now.questions.length > 0 && unsure > 0 && say(SAY.andUnsure, num(unsure)), same: now.differs.length > 0 && say(SAY.withDiffers, num(now.differs.length)) }
  const top = h('div', {}, h('h1.sr', { id: 'title', tabindex: '-1' }, say(SAY.title)),
    h('div.told', { style: 'margin-top:6px' }, S.example ? [h('span', {}, say(SAY.exampleNote)), h('button.quiet', { id: 'back', onclick: ownLists }, say(SAY.myOwn))] : h('button.link', { id: 'back', onclick: () => { S.view = 'start'; draw(); $('compare')?.focus() } }, say(SAY.back))),
    S.run.nothing && h('p.alarm', { id: 'nothing', role: 'alert' }, say(S.run.key ? SAY.nothingCode : SAY.nothing), ' ', h('button.link', { id: 'to-columns', onclick: () => { S.view = 'start'; S.columns = true; draw(); $('columns')?.scrollIntoView({ block: 'nearest' }) } }, say(SAY.columns))),
    h('div.sum', {}, ['same', 'look', 'a', 'b'].map(group => h('button.group', { id: 'group-' + group, 'aria-pressed': String(S.group === group), onclick: () => show(group) }, drawing(group), h('strong', {}, num(counts[group])), ' ', h('span', {}, title(group)), small[group] && [' ', h('small', {}, small[group])]))),
    S.used.length > 0 && h('div.told', {}, h('span', {}, say(SAY.used, num(S.used.length))), h('button.link', { id: 'again', onclick: askAgain }, say(SAY.again))),
    S.group === 'look' && drawQuestion(kind),
    h('div.saver', { style: S.group === 'look' && now.questions.length ? 'margin-top:26px' : '' }, saveButton((now.questions.length > 0 || waiting_() > 0) && S.group === 'look')))
  return { top, below: [S.group === 'look' ? drawUnsure() : drawGroup(), drawDoubles()] }
}
function show(group, part = 'all') { S.group = group; S.part = part; S.tie = ''; S.shown = STEP; S.search = ''; S.found = null; $('news').textContent = ''; draw(); announce() }
const saveButton = quiet => h(quiet ? 'button.quiet' : 'button.btn.main', { id: 'save', style: quiet ? 'min-height:52px;font-weight:600' : '', onclick: save }, say(SAY.save))
const undoButton = () => S.undo.length > 0 && h('button.link', { id: 'undo', onclick: undo }, say(SAY.undo))

function drawQuestion(kind) {
  const { now } = S, options = now.questions[0], more = waiting_()
  const later = more > 0 && h('p.sub', {}, say(SAY.later, num(more))), { id, words, pairs: easy } = alike()
  const forAll = easy.length > 1 && h('button.quiet', { id, onclick: () => { decide(easy, 'same'); announce() } }, say(words, num(easy.length)))
  if (!options) return h('section.quest', {}, h('h2', {}, more > 0 ? say(SAY.stillOpen, num(more)) : say(SAY.done)), h('p.sub', {}, say(more > 0 ? SAY.stillSave : SAY.doneSave)),
    more > 0 && h('div.answers', { style: 'margin-top:18px' }, h('button.btn.main', { id: 'more', onclick: askMore }, say(SAY.more, num(Math.min(FEW, more))))),
    h('div.small', {}, now.differs.length > 0 && h('button.quiet', { id: 'see-differs', onclick: () => show('same', 'differs') }, say(SAY.seeDiffers, num(now.differs.length))), forAll, undoButton()))
  const [pair] = options, many = options.length > 1, hidden = S.run.more.get(pair.a) ?? 0
  const fresh = S.last !== pair; S.last = pair
  return h('section.quest', { id: 'quest' }, h('h2', {}, say(many ? SAY.which[kind] : SAY.ask[kind])), h('p.sub', {}, say(SAY.left, num(now.questions.length)), many && [' · ', say(SAY.fitting, num(options.length), listName('b'))]),
    h('div.tile' + (many ? '.many' : '') + (fresh ? '.in' : ''), {}, drawSide('a', pair, !many), many ? drawChoices(options) : drawSide('b', pair)),
    many && looksPaidTwice(options) && h('p.why', { id: 'both-same' }, say(SAY.bothSame)),
    many ? hidden > 0 && h('p.why', {}, say(SAY.moreFit, num(hidden))) : h('p.why', {}, reason(pair)),
    h('div.ask-bar', {}, h('div.answers', {}, !many && h('button.btn.main', { id: 'yes', onclick: () => answer('same') }, h('kbd', {}, '1'), say(SAY.yes[kind])), h('button.btn.no', { id: 'no', onclick: () => answer('no') }, h('kbd', {}, '0'), say(many ? SAY.noneOf[kind] : SAY.no[kind]))),
      h('div.small', {}, forAll, h('button.link', { id: 'skip', onclick: () => answer('skip') }, say(SAY.skip)), undoButton(), h('span.keys', {}, many ? say(SAY.keysMany, Math.min(8, options.length)) : say(SAY.keys)))), later)
}

const sumAt = (side, i) => readAmount(S[side].rows[i][S[side].roles.indexOf('amount')] ?? '')?.value
/** Two rows on one tile with the same name and the same amount: the most expensive mistake has its own sentence. */
function looksPaidTwice(options) {
  const rows = options.map(({ b }) => sumAt('b', b) && `${plain(nameAt('b', b))} ${sumAt('b', b)}`).filter(Boolean)
  return new Set(rows).size < rows.length
}

// ---- searching: at once by letters, and a moment later by the engine, which finds ياسر for "yaser"

const plain = text => latin(text).toLowerCase().normalize('NFKD').replace(/[\p{M}\u0640]/gu, '').replace(/[ىی]/g, 'ي').replace(/ة/g, 'ه').replace(/[^\p{L}\p{N}]+/gu, ' ').trim()
const fits = text => { const words = plain(S.search).split(' ').filter(Boolean), all = plain(text); return words.every(word => all.includes(word)) }
const nameRows = new WeakMap() // only the names go to the engine
async function finds(side, text, most) {
  const list = S[side]
  if (!nameRows.has(list.rows)) nameRows.set(list.rows, {})
  const kept = nameRows.get(list.rows), roles = list.roles.join()
  if (kept.roles !== roles) { const use = list.roles.map((role, c) => c).filter(c => NAMES.includes(list.roles[c]) || list.roles[c] === 'name2'); Object.assign(kept, { roles, list: { rows: [list.head, ...list.rows].map(row => use.map(c => row[c])), roles: use.map(c => list.roles[c]) } }) }
  if (!kept.list.roles.length) return []
  return ((await engine({ op: 'find', text, most, list: kept.list })).rows ?? []).map(({ row }) => row - 1)
}
let searching
function search(text) {
  S.search = text; S.shown = STEP; S.found = null; fill(); clearTimeout(searching)
  if (/\p{L}{2}/u.test(text)) searching = setTimeout(async () => {
    const { group, run } = S, sides = group === 'same' ? SIDES : [group], rows = await Promise.all(sides.map(side => finds(side, text, 1000)))
    if (S.search !== text || S.run !== run || S.group !== group) return
    S.found = Object.fromEntries(sides.map((side, i) => [side, new Set(rows[i])])); fill()
  }, 120)
}
/** Only the rows are drawn again while somebody types, so the field keeps its letters and its place. */
function fill() { const old = $('found'); if (old) old.replaceWith(drawFound()); const news = $('found'); listen(news ? say(SAY.rows, news.dataset.count) : '') }

let drawFound = () => h('div', { id: 'found' })
function drawList(title, lead, none, all, one, textOf, isFound, box, between) {
  drawFound = () => {
    const found = S.search.trim() ? all.filter(item => fits(textOf(item)) || S.found && isFound(item)) : all, rest = found.length - S.shown
    return h('div', { id: 'found', 'data-count': num(found.length) }, found.length ? h(box, {}, found.slice(0, S.shown).map(one)) : h('p.empty', {}, S.search.trim() ? say(SAY.none.search) : none),
      rest > 0 && h('button.btn', { id: 'show-more', style: 'margin-top:8px', onclick: () => { S.shown += 4 * STEP; draw() } }, say(SAY.showMore, num(Math.min(rest, 4 * STEP)))))
  }
  return h('section.list', {}, between, h('div.head', {}, h('div', {}, h('h2', {}, title), all.length > 0 && lead && h('p', {}, lead)),
    all.length > 8 && h('input', { type: 'search', id: 'search', value: S.search, placeholder: say(SAY.search), 'aria-label': say(SAY.search), oninput: event => search(event.target.value) })), drawFound())
}
const places = (side, i, money = true) => { const list = S[side], row = list.rows[i]; return [say(SAY.row, num(list.places[i])), ...['town', 'phone', money ? 'amount' : ''].map(role => (row[list.roles.indexOf(role)] ?? '').trim()).filter(Boolean).map(value)].map((part, k) => [k > 0 && ' · ', part]) }
const pairText = pair => [...S.a.rows[pair.a], ...S.b.rows[pair.b]].join(' ')
const by = pair => pair.by === 'you' && pair.state === 'same' && !pair.facts.some(({ code }) => code === 'decided') && [h('em', {}, say(SAY.byYou)), ' · ']
const apart = pair => h('button.link', { id: 'apart-' + pair.at, 'aria-label': `${say(SAY.notSame)}: ${nameAt('a', pair.a)}`, onclick: () => { decide([pair], 'no'); tell(say(SAY.lost), undo) } }, say(SAY.notSame))
const drawPair = action => pair => {
  const differs = action && S.differs.get(pair.at) || []
  return h('li.match', {}, SIDES.map(side => h('div', {}, h('b', { dir: 'auto' }, action ? nameAt(side, pair[side]) : marked(side, pair)), h('small', {}, places(side, pair[side])))),
    h('div.because', {}, h('span', {}, by(pair), reason(pair), differs.length > 0 && [' ', h('button.link.other', { 'aria-label': `${say(SAY.differs)}: ${nameAt('a', pair.a)}`, onclick: () => show('same', 'differs') }, say(SAY.differs), ': ', differs.map(({ tie }, k) => [k > 0 && (S.lang === 'ar' ? '، ' : ', '), name(headOf(S.a, tie.a))]))]), action && apart(pair)))
}
const moreIn = by => say(SAY.moreIn, iso(num(Math.abs(by))), listName(by > 0 ? 'b' : 'a'))
/** One tile for each row with a difference: the cells that differ are marked, above each other or side by side. */
function drawDiffer(pair) {
  const differs = S.differs.get(pair.at).filter(({ tie }) => !S.tie || S.tie === tieName(tie)), amounts = differs.filter(({ by }) => by)
  const cell = (side, { tie, [side]: text }) => [h('dt', {}, name(headOf(S[side], tie[side]))), h('dd', {}, text?.trim() ? h('mark', {}, value(text.trim())) : h('mark.none', {}, say(SAY.emptyCell)))]
  return h('li.match', {}, SIDES.map(side => h('div', {}, h('b', { dir: 'auto' }, nameAt(side, pair[side])), h('small', {}, places(side, pair[side], false)), h('dl.cells', {}, differs.map(differ => cell(side, differ))))),
    h('div.because', {}, h('span', {}, by(pair), amounts.map(({ tie, by }, k) => [k > 0 && ' · ', amounts.length > 1 && [name(headOf(S.a, tie.a)), ': '], moreIn(by)])), apart(pair)))
}
const tieName = tie => `${tie.a}-${tie.b}`, tieTitle = tie => { const a = headOf(S.a, tie.a), b = headOf(S.b, tie.b); return plain(a) === plain(b) ? [name(a)] : [name(a), ' – ', name(b)] }
function drawTies() {
  const count = tie => S.now.differs.filter(pair => S.differs.get(pair.at).some(differ => tieName(differ.tie) === tieName(tie))).length
  const free = S.a.head.map((_, c) => c).filter(c => ![...NAMES, 'name2'].includes(S.a.roles[c]) && S.a.roles[c] !== S.run.key), other = S.b.head.map((_, c) => c).filter(c => ![...NAMES, 'name2'].includes(S.b.roles[c]) && S.b.roles[c] !== S.run.key)
  return h('div.ties', {}, S.ties.length ? h('div.chips', { role: 'group', 'aria-label': say(SAY.compared) }, h('span', {}, say(SAY.compared)), S.ties.map(tie => h('button.chip', { id: 'tie-' + tieName(tie), 'aria-pressed': String(S.tie === tieName(tie)), onclick: () => { S.tie = S.tie === tieName(tie) ? '' : tieName(tie); S.shown = STEP; draw() } }, tieTitle(tie), ' ', h('b', {}, num(count(tie)))))) : h('p.note', {}, say(SAY.noTies)),
    (free.length > 0 && other.length > 0) && h('button.link', { id: 'open-ties', 'aria-expanded': String(S.openTies), onclick: () => { S.openTies = !S.openTies; draw() } }, say(S.openTies ? SAY.closeTies : SAY.changeTies)),
    S.openTies && h('div.settle', {}, h('h3', {}, say(SAY.tiesLead, listName('a'), listName('b'))), h('div.tie-rows', {}, free.map(c => h('div.col', {}, h('div', {}, h('b', { dir: 'auto', id: 'tie-of-' + c }, headOf(S.a, c)), two(S.a, c)),
      h('select', { id: 'tie-to-' + c, 'aria-labelledby': 'tie-of-' + c, onchange: event => changeTie(c, +event.target.value) }, h('option', { value: -1 }, say(SAY.noTie)), other.map(d => h('option', { value: d, selected: S.ties.some(tie => tie.a === c && tie.b === d) }, headOf(S.b, d)))))))))
}
function drawGroup() {
  const { now, group } = S, undone = S.undo.length > 0 && h('div.undone', {}, undoButton())
  if (group === 'same') {
    const parts = h('div.parts', { role: 'group', 'aria-label': say(SAY.groups.same) }, [['all', now.same.length], ['differs', now.differs.length]].map(([part, n]) => h('button', { id: 'part-' + part, 'aria-pressed': String(S.part === part), onclick: () => show('same', part) }, say(SAY[part]), ' ', h('b', {}, num(n)))))
    const isFound = pair => S.found.a.has(pair.a) || S.found.b.has(pair.b)
    if (S.part === 'all') return [undone, drawList(say(SAY.groups.same), say(SAY.sameLead), say(SAY.none.same), now.same, drawPair(true), pairText, isFound, 'ul.matches', parts)]
    const shown = S.tie ? now.differs.filter(pair => S.differs.get(pair.at).some(({ tie }) => tieName(tie) === S.tie)) : now.differs
    const sums = S.ties.filter(tie => !S.tie || S.tie === tieName(tie)).map(tie => [tie, shown.flatMap(pair => S.differs.get(pair.at)).filter(differ => tieName(differ.tie) === tieName(tie) && differ.by)]).filter(([, all]) => all.length > 1).map(([tie, all]) => [tie, Math.round(all.reduce((sum, { by }) => sum + by, 0) * 100) / 100]).filter(([, sum]) => sum)
    return [undone, drawList(say(SAY.differs), [say(SAY.differsLead), sums.map(([tie, sum]) => [' ', h('strong', {}, say(SAY.together, iso(headOf(S.a, tie.a)), iso(num(Math.abs(sum))), listName(sum > 0 ? 'b' : 'a')))])], S.ties.length ? say(SAY.noDiffers) : '', shown, drawDiffer, pairText, isFound, 'ul.matches', [parts, drawTies()])]
  }
  const other = group === 'a' ? 'b' : 'a', matched = new Set(now.same.map(pair => pair[group])), also = new Map() // the same name twice, and the other row is found
  for (const { rows } of S.run['doubles_' + group]) for (const i of rows) { const with_ = rows.find(j => j !== i && matched.has(j - 1)); if (with_ !== undefined) also.set(i - 1, with_ - 1) }
  return [undone, drawList(say(SAY.only, listName(group)), say(SAY.onlyLead, listName(other)), say(SAY.none.only, listName(group)), now[group], i => h('li.single', {}, h('b', { dir: 'auto' }, nameAt(group, i)), h('small', {}, places(group, i)), also.has(i) && h('small.also', {}, say(SAY.also, num(S[group].places[also.get(i)]))), h('button.link', { id: `find-${group}-${i}`, 'aria-label': `${say(SAY.find, listName(other)).replace(/[\u2068\u2069]/g, '')}: ${nameAt(group, i)}`, onclick: () => openHand(group, i) }, say(SAY.find, listName(other)))), i => S[group].rows[i].join(' '), i => S.found[group].has(i), 'ul.singles')]
}
function drawUnsure() {
  const all = S.now.unsure.flat(); if (!all.length) return null
  return h('div.list', {}, h('details', { open: S.openUnsure, ontoggle: event => { S.openUnsure = event.target.open } }, h('summary', {}, `${say(SAY.notSure)}: ${num(S.now.unsure.length)}`), h('ul.matches', { style: 'margin-top:14px' }, all.slice(0, 200).map(drawPair(false)))))
}
function drawDoubles() {
  const doubles = SIDES.flatMap(side => paidFirst(S[side], S.run['doubles_' + side]).map(({ rows, paid }) => ({ side, paid, rows: rows.map(i => i - 1) }))).sort((x, y) => y.paid - x.paid), paid = doubles.filter(double => double.paid).length; if (!doubles.length) return null
  return h('details.doubles', { open: S.openDoubles, ontoggle: event => { S.openDoubles = event.target.open } }, h('summary', {}, say(S.run.key ? SAY.twiceCode : SAY.twice, num(doubles.length)), paid > 0 && [' · ', say(SAY.paidTimes, num(paid))]),
    h('ul', {}, doubles.slice(0, 200).map(({ side, rows, paid }) => h('li', {}, pips(side === 'b'), ' ', h('bdi', {}, nameAt(side, rows[0])), ' · ', listed(rows.map(i => say(SAY.row, num(S[side].places[i])))), paid && [' · ', h('strong', {}, say(SAY.paidTwice))]))))
}
function drawMemory() {
  if (!store.works) return h('section.remember', {}, h('p', {}, say(SAY.noMemory)))
  return h('section.remember', {}, h('label.check', {}, h('input', { type: 'checkbox', id: 'memory', checked: store.on, onchange: event => { store.on = event.target.checked; store.save(); draw() } }), say(SAY.memory)),
    h('p', {}, say(SAY.memoryNote)), store.count() > 0 && h('button.link', { id: 'forget', onclick: () => throwAway(Object.keys(store.answers), say(SAY.forgotten)) }, say(SAY.forget, num(store.count()))))
}
const drawTrust = () => h('section.trust', {}, h('h2', {}, say(SAY.trust)), h('ul', {}, SAY.trustPoints.map(point => h('li', {}, h('b', {}, point[S.lang][0]), point[S.lang][1]))), h('p', {}, say(SAY.trustNote)))

// ---- the window for matching by hand

function openHand(side, i) {
  const other = side === 'a' ? 'b' : 'a', partner = new Map(S.now.same.map(pair => [pair[other], pair[side]])); let now = 0
  const results = h('div.hits', { id: 'hits' }), field = h('input', { type: 'search', id: 'hand-search', dir: 'auto', autocomplete: 'off', oninput: () => find(field.value) })
  field.defaultValue = S.run.key ? '' : nameAt(side, i)
  const box = h('dialog.hand', { id: 'hand', 'aria-labelledby': 'hand-title', onclose: () => { box.remove(); $(`find-${side}-${i}`)?.focus() } },
    h('div.hand-top', {}, h('h2', { id: 'hand-title' }, say(SAY.findTitle, listName(other))), h('button.btn', { id: 'hand-close', onclick: () => box.close() }, say(SAY.close))),
    h('div.for', {}, h('b', { dir: 'auto' }, nameAt(side, i)), h('small', {}, places(side, i))),
    h('label', { for: 'hand-search' }, say(SAY.findLabel)), field, results)
  const hit = j => {
    const text = [h('b', { dir: 'auto' }, nameAt(other, j)), h('small', {}, places(other, j))]
    if (partner.has(j)) return h('div.hit.taken', {}, text, h('small', {}, say(SAY.taken, iso(nameAt(side, partner.get(j))))))
    return h('button.hit', { onclick: async () => { box.close(); await matchByHand(side, i, j) } }, text)
  }
  async function find(text) {
    const mine = ++now, words = plain(text).split(' ').filter(Boolean), list = S[other]
    let near = /\p{L}{2}/u.test(text) ? await finds(other, text, 1000) : []
    if (!near.length && words.length > 1 && text === field.defaultValue) { // the whole name fits nobody: some of its words may, and the more of them the better
      const times = new Map(); for (const word of text.split(/[\s,،]+/).filter(word => /\p{L}{3}/u.test(word))) for (const j of await finds(other, word, 1000)) times.set(j, (times.get(j) ?? 0) + 1)
      near = [...times].sort(([, x], [, y]) => y - x).map(([j]) => j)
    }
    if (mine !== now) return
    const letters = words.length ? list.rows.map((row, j) => j).filter(j => { const all = plain(list.rows[j].join(' ')); return words.every(word => all.includes(word)) }) : []
    const sum = sumAt(side, i), other_ = j => sum === undefined || sumAt(other, j) !== sum
    const rows = [...new Set([...near, ...letters])].sort((x, y) => partner.has(x) - partner.has(y) || other_(x) - other_(y)).slice(0, 20) // who has no partner yet comes first, and of these the one with the same amount
    const open = rows.length ? [] : S.now[other].slice(0, 20), none = !rows.length && [text.trim() && say(SAY.findNone), open.length && say(SAY.findOpen, listName(other))].filter(Boolean).join(' ')
    results.replaceChildren(...(none ? [h('p.empty', {}, none)] : []), ...[...rows, ...open].map(hit)); listen(none || say(SAY.rows, rows.length))
  }
  document.body.append(box); box.showModal(); field.focus(); field.select(); find(field.value)
}

// ---- the Excel file

/** book.js writes the sheets. The page gives it the words, with the names of the lists in them, and the answers for the hidden sheet. */
function sheetsOut() {
  const X = SAY.excel, both = text => ({ en: text, ar: text }), any = own('a') || own('b')
  const words = (side, plain, named) => own(side) ? both(say(named, own(side))) : plain, short = side => own(side) || say(side === 'a' ? SAY.inA : SAY.inB)
  const excel = { ...X, sheets: { ...X.sheets, a: words('a', X.sheets.a, SAY.only), b: words('b', X.sheets.b, SAY.only) }, rowA: words('a', X.rowA, X.rowOwn), rowB: words('b', X.rowB, X.rowOwn), inA: words('a', X.inA, X.inOwn), inB: words('b', X.inB, X.inOwn), valueA: words('a', X.valueA, X.valueOwn), valueB: words('b', X.valueB, X.valueOwn), difference: any ? both(say(X.differenceOwn, short('a'), short('b'))) : X.difference }
  const told = new Map(S.run.pairs.map(pair => { const text = ['same', 'ask', 'later', 'skip'].includes(pair.state) ? reason(pair) : ''; return [pair, { ...pair, en: text, ar: text }] })), { now } = S
  const keys = new Set([...S.taken, ...S.used, ...S.run.pairs.filter(pair => pair.by === 'you').map(pair => pair.key)]) // every answer that belongs to these lists
  const answers = Object.fromEntries([...keys].filter(key => key && key in store.answers).map(key => [key, store.answers[key] ? 'same' : 'different']))
  const list = side => ({ ...S[side], title: titleOf(S[side]) }), a = list('a'), b = list('b')
  return resultSheets({
    lang: S.lang, SAY: { ...SAY, excel, listA: words('a', SAY.listA, { en: name => name, ar: name => name }), listB: words('b', SAY.listB, { en: name => name, ar: name => name }) }, a, b,
    now: { ...now, same: now.same.map(pair => told.get(pair)), rows: now.rows.map(options => options.map(pair => told.get(pair))) }, pairs: [...told.values()], doubles: { a: S.run.doubles_a, b: S.run.doubles_b },
    ties: S.ties, differs: S.differs, answers, made: today(), nameOf: (list, i) => nameAt(list === a ? 'a' : 'b', i),
  })
}
const today = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}` }
async function save() {
  tell(say(SAY.saving))
  const blob = await writeBook(sheetsOut(), S.lang === 'ar'), file = `${say(SAY.excel.file)}-${today()}.xlsx`
  const link = h('a', { href: URL.createObjectURL(blob), download: file }); document.body.append(link); link.click(); link.remove(); setTimeout(() => URL.revokeObjectURL(link.href), 60_000)
  S.unsaved = false; tell(say(SAY.saved, iso(file)))
}

// ---- start

addEventListener('keydown', event => {
  if (S.view !== 'result' || S.group !== 'look' || $('hand') || event.metaKey || event.ctrlKey || event.altKey || /^(input|textarea|select)$/i.test(event.target.tagName)) return
  const digit = /^(?:Digit|Numpad)(\d)$/.exec(event.code)?.[1] // the same key means the same in both kinds of question
  if (event.code === 'Backspace') { event.preventDefault(); undo(); return }
  if (!digit || event.repeat) return
  event.preventDefault()
  if (digit === '0') answer('no'); else if (digit === '9') answer('skip'); else answer('same', digit - 1)
})
for (const type of ['dragover', 'drop']) addEventListener(type, event => event.preventDefault()) // a file beside the tile must not open instead of the page
addEventListener('drop', event => { if (S.view === 'start' && event.dataTransfer?.files.length) { const files = event.dataTransfer.files; if (files.length > 1) { addFile('a', files[0]); addFile('b', files[1]) } else addFile(isList(S.a) || S.a?.busy ? 'b' : 'a', files[0]) } })
addEventListener('beforeunload', event => { if (S.unsaved && !S.example) { event.preventDefault(); event.returnValue = true } }) // the browser asks in its own words
matchMedia('(prefers-color-scheme: dark)').addEventListener?.('change', () => { if (!S.theme) draw() })
store.open()
if (typeof DecompressionStream === 'undefined' || typeof WebAssembly === 'undefined') S.error = 'browser'
draw()
