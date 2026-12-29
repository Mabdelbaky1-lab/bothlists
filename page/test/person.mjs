// What a person can do with the page, the same in every browser: press a button by its words, choose a file, paste, answer, save.
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { browser } from './browser.mjs'
import { serve } from './serve.mjs'

const here = name => fileURLToPath(new URL(name, import.meta.url))
/** All words of the page, so that a test never repeats a sentence that somebody may still improve. */
export const { NAME, SAY } = new Function(readFileSync(here('../src/words.js'), 'utf8') + '\nreturn { NAME, SAY }')()
export const PYTHON = process.env.PYTHON || (process.platform === 'darwin' ? '/usr/bin/python3' : 'python3')

const HANDS = `
const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)], flat = t => t.replace(/[\\u2066-\\u2069\\u200e\\u200f]/g, '').replace(/\\s+/g, ' ').trim()
const text = (s = '#app') => flat($(s)?.innerText ?? ''), rest = ms => new Promise(r => setTimeout(r, ms))
const until = async (f, what = String(f), ms = 30000) => { const end = Date.now() + ms; for (;;) { let r; try { r = f() } catch {} if (r) return r; if (Date.now() > end) throw new Error('waited too long for ' + what + '; the page says: ' + text().slice(0, 300)); await rest(25) } }
const seen = e => e.getClientRects().length > 0 && getComputedStyle(e).visibility !== 'hidden'
const named = (words, inside = document) => { const all = [...inside.querySelectorAll('button, summary, label, a')].filter(seen), own = e => flat(e.innerText), short = e => flat([...e.childNodes].filter(n => n.nodeName !== 'KBD').map(n => n.textContent).join('')); return all.find(e => own(e) === words || short(e) === words) ?? all.find(e => own(e).includes(words)) }
/** Brings something to the middle of the window and looks whether a finger would really hit it. */
const aim = e => { e.scrollIntoView({ block: 'center', behavior: 'instant' }); const r = e.getBoundingClientRect(), x = r.x + r.width / 2, y = r.y + r.height / 2, top = document.elementFromPoint(x, y); if (!top || !(e.contains(top) || top.contains(e))) throw new Error('covered: ' + flat(e.innerText) + ' by ' + (top?.outerHTML ?? 'nothing').slice(0, 120)); return [x, y] }
const counts = () => $$('.group strong').map(e => +e.textContent.replace(/\\D/g, ''));
`
export class Person {
  constructor(page, address, lang) { this.page = page; this.address = address; this.lang = lang }
  js(code) { return this.page.js(HANDS + code) }
  words(w, ...values) { const it = w[this.lang]; return typeof it === 'function' ? it(...values) : it }
  /** Opens the page anew. The memory stays, unless fresh. */
  async open({ fresh = false } = {}) {
    if (fresh) { await this.page.go(new URL('/empty', this.address).href); await this.js(`localStorage.clear(); localStorage.setItem('bothlists.settings', '{"lang":"${this.lang}"}')`) }
    await this.page.go(this.address); await this.js(`await until(() => $('#app button'), 'the page')`); return this
  }
  async touch(find, what) {
    const at = await this.js(`return aim(await until(() => ${find}, ${JSON.stringify(what)}))`)
    if (this.page.direct) { const mouse = (type, more) => this.page.direct('Input.dispatchMouseEvent', { type, x: at[0], y: at[1], button: 'left', clickCount: 1, ...more }); await mouse('mousePressed', { buttons: 1 }); await mouse('mouseReleased') }
    else await this.js(`(${find}).click()`)
  }
  /** press(SAY.save) or press('#yes'), and inside a part of the page: press(SAY.choose, '#half-b') */
  press(what, inside = 'body') {
    const words = typeof what === 'string' ? what : this.words(what)
    return /^[#.]/.test(words) ? this.touch(`$(${JSON.stringify(words)})`, words) : this.touch(`named(${JSON.stringify(words)}, $(${JSON.stringify(inside)}))`, `the button "${words}"`)
  }
  text(selector) { return this.js(`return text(${JSON.stringify(selector ?? '#app')})`) }
  counts() { return this.js('return counts()') }
  async loaded(side) { await this.js(`await until(() => $('#half-${side} .file, #half-${side} .error'), 'list ${side}')`) }
  async file(side, ...files) { await this.page.file('#file-' + side, ...files); await this.loaded(side) }
  /** Rows of cells, as somebody copies them out of Excel, or a text. */
  async paste(side, rows) {
    const text = Array.isArray(rows) ? rows.map(row => [].concat(row).join('\t')).join('\n') : rows
    await this.touch(`$('#paste-${side}') ?? named(${JSON.stringify(this.words(SAY.paste))}, $('#half-${side}'))`, 'paste ' + side)
    await this.js(`const e = await until(() => $('#text-${side}')); e.focus(); e.value = ${JSON.stringify(text)}; e.dispatchEvent(new Event('input', { bubbles: true }))`)
    await this.press(SAY.useThese, '#half-' + side); await this.loaded(side)
  }
  async compare() { await this.press('#compare'); return this.result() }
  async result() { await this.js(`await until(() => counts().length === 4, 'the result', 60000)`); return this.counts() }
  async pasted(a, b) { await this.paste('a', a); await this.paste('b', b); return this.compare() }
  async group(name) { await this.press('#group-' + name) }
  /** A key, and then as long as the tile needs to go away. */
  async key(key) { const before = await this.js(`return $('#app').innerHTML.length + text()`); await this.page.key(key); await this.js(`const end = Date.now() + 700; while (Date.now() < end && $('#app').innerHTML.length + text() === ${JSON.stringify(before)}) await rest(20); while (document.querySelector('.tile.yes, .tile.no')) await rest(20)`) }
  async settle() { await this.js(`await rest(40); while (document.querySelector('.tile.yes, .tile.no')) await rest(20)`) }
  async answer(yes) { await this.press(yes ? '#yes' : '#no'); await this.settle() }
  /** Yes to every question; where several rows fit, the first one. */
  async answerAll() { for (let i = 0; i < 60 && await this.js(`return !!$('#yes, #pick-0')`); i++) { await this.press(await this.js(`return $('#yes') ? '#yes' : '#pick-0'`)); await this.settle() } }
  /** The Excel file that the button writes, read by a program that shares no code with the page. */
  async save(folder, name = 'result.xlsx') {
    await this.js('window.__saved = null'); await this.press('#save')
    const [title, data] = await this.js(`const s = await until(() => window.__saved, 'the Excel file'); return [s.name, await new Promise(r => { const f = new FileReader(); f.onload = () => r(f.result.split(',')[1]); f.readAsDataURL(s.blob) })]`)
    const file = path.join(folder, name); writeFileSync(file, Buffer.from(data, 'base64')); return { title, file, book: readBook(file) }
  }
  async faults() { return [...this.page.faults, ...(await this.js('return window.__faults ?? []'))] }
}
export function readBook(file) {
  const r = spawnSync(PYTHON, ['-I', here('book.py'), file], { encoding: 'utf8', maxBuffer: 1 << 28 })
  if (r.status !== 0) throw new Error('The Excel file is not right: ' + r.stderr.slice(-600))
  const book = JSON.parse(r.stdout); book.sheet = words => { const s = book.sheets.find(s => s.name === words); if (!s) throw new Error(`no sheet "${words}", only ${book.sheets.map(s => s.name).join(', ')}`); return s }
  return book
}

/** Runs parts side by side, each with a page and a memory of its own.   parts: { 'name': async ({ p, ok, folder }) => {} } */
export async function run(parts, { kind = process.argv[2] ?? 'chrome', only = process.argv[3], atOnce = kind === 'firefox' ? 2 : 4, needs = {}, server = {} } = {}) {
  const folder = mkdtempSync(path.join(tmpdir(), 'bothlists-files-')); let bad = 0, good = 0
  const made = spawnSync(PYTHON, ['-I', here('files.py'), folder], { encoding: 'utf8' }); if (made.status !== 0) { console.error(made.stderr); process.exit(1) }
  const s = await serve(server); let b
  try {
    b = await browser(kind); const queue = Object.entries(parts).filter(([name]) => !only || name.includes(only))
    if (!queue.length) throw new Error('No part has this name. There are: ' + Object.keys(parts).join(', '))
    await Promise.all(Array.from({ length: atOnce }, async () => {
      for (let next; (next = queue.shift());) {
        const [name, work] = next, said = [], begin = Date.now(), people = []
        const ok = (what, is, want = true) => { is ??= null; if (JSON.stringify(is) === JSON.stringify(want)) good++; else { bad++; said.push(`  WRONG ${what}: is ${JSON.stringify(is)?.slice(0, 700)}, wanted ${JSON.stringify(want)?.slice(0, 700)}`) } }
        const person = async ({ lang = 'en', address = s.page, ...more } = {}) => { const one = new Person(await b.page({ w: 1280, h: 860, ...more }), address, lang); people.push(one); return address === s.page ? one.open({ fresh: true }) : one }
        try {
          await work({ person, ok, folder, kind, server: s, browser: b, say: line => said.push('        ' + line) })
          for (const one of people) if (!one.mayFail) ok('no fault in the page', await one.faults(), [])
        } catch (error) { bad++; said.push('  WRONG ' + String(error.message).slice(0, 900)) }
        for (const one of people) await one.page.close().catch(() => {})
        console.log(`${said.some(l => l.startsWith('  WRONG')) ? 'WRONG' : 'good '} ${((Date.now() - begin) / 1000).toFixed(1).padStart(5)} s  ${name}${said.length ? '\n' + said.join('\n') : ''}`)
      }
    }))
    console.log(`${good} good, ${bad} wrong, in ${b.version}`)
  } catch (error) { bad++; console.error(error.message) } finally { await b?.stop(); await s.stop(); rmSync(folder, { recursive: true, force: true }) }
  process.exit(bad ? 1 : 0)
}
