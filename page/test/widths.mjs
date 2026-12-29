// Does anything stick out, get too small or too pale? Every state, eight widths, both languages, light and dark.   node page/test/widths.mjs [browser] [part of a name]
import path from 'node:path'
import { pause } from './browser.mjs'
import { SAY, run } from './person.mjs'
// 305 is a window of 320 with a classic scroll bar, as on Linux and on many Windows computers
const WIDTHS = [305, 320, 390, 600, 768, 900, 1100, 1360, 1920]
const LOOK = `
const wide = document.documentElement.scrollWidth - document.documentElement.clientWidth, out = [], who = e => (e.id ? '#' + e.id : e.tagName.toLowerCase() + (e.className && typeof e.className === 'string' ? '.' + e.className.split(' ')[0] : '')) + ' "' + flat(e.innerText ?? '').slice(0, 30) + '"'
if (wide > 0) out.push('sticks out by ' + wide + ' of ' + innerWidth + ': ' + $$('#app *').filter(e => { const r = e.getBoundingClientRect(); return r.width && (r.right > document.documentElement.clientWidth + .5 || r.left < -.5) }).slice(-3).map(who).join(', '))
const letters = e => [...e.childNodes].some(n => n.nodeType === 3 && n.data.trim())
const light = c => { const [r, g, b] = c.map(v => { v /= 255; return v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4 }); return .2126 * r + .7152 * g + .0722 * b }
const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true }), known = new Map
const rgba = c => { if (!known.has(c)) { pen.clearRect(0, 0, 1, 1); pen.fillStyle = c; pen.fillRect(0, 0, 1, 1); const d = [...pen.getImageData(0, 0, 1, 1).data]; known.set(c, [d.slice(0, 3), d[3] / 255]) } return known.get(c) }
const back = e => { const layers = []; for (let x = e; x; x = x.parentElement) { const s = getComputedStyle(x), [c, a] = rgba(s.backgroundColor); if (s.backgroundImage !== 'none') return null; if (a) layers.push([c, a]); if (a === 1) break } let now = [255, 255, 255]; for (const [c, a] of layers.reverse()) now = now.map((v, i) => v * (1 - a) + c[i] * a); return now }
for (const e of $$($('dialog[open]') ? 'dialog[open], dialog[open] *' : '#app *')) {
  if (!seen(e) || e.closest('.sr, [aria-hidden=true], svg')) continue
  const s = getComputedStyle(e), r = e.getBoundingClientRect()
  if (e.matches('button, select, summary, .check, input[type=search], input[type=text]') && r.height < (e.parentElement.tagName === 'SPAN' && letters(e.parentElement) ? 24 : 39.5)) out.push('low: ' + who(e) + ' ' + r.height.toFixed(1))
  if (!letters(e)) continue
  if (parseFloat(s.fontSize) < 15 && e.tagName !== 'KBD') out.push('small: ' + who(e) + ' ' + s.fontSize)
  if (e.scrollWidth > e.clientWidth + 1 && s.display !== 'inline' && s.overflowX !== 'visible' && s.textOverflow !== 'ellipsis' && e.clientWidth) out.push('cut off: ' + who(e))
  if (r.width && (r.left < -1 || r.right > document.documentElement.clientWidth + 1)) out.push('outside: ' + who(e))
  if (e.matches('.samples bdi') && e.innerText.length <= 12 && e.scrollWidth > e.clientWidth + 1) out.push('a short example is cut off: ' + who(e))
  const behind = back(e)
  if (behind) { const [c, a] = rgba(s.color), front = c.map((v, i) => v * a + behind[i] * (1 - a)), [x, y] = [light(front), light(behind)].sort((x, y) => y - x), ratio = (x + .05) / (y + .05); if (ratio < (parseFloat(s.fontSize) >= 24 ? 3 : 4.5)) out.push('pale: ' + who(e) + ' ' + ratio.toFixed(2)) }
}
return [...new Set(out)]`
const parts = {}
for (const lang of ['en', 'ar']) for (const dark of [false, true]) parts[`${lang}, ${dark ? 'dark' : 'light'}`] = async ({ person, ok, folder }) => {
  const p = await person({ lang, dark })
  const all = async (state, widths = WIDTHS) => { for (const w of widths) { await p.page.size(w, 860); let seen = await p.js(LOOK); if (seen.length) { await pause(600); seen = await p.js(LOOK) } /* only what stays counts, not a picture in between */ ok(`${state}, ${w} wide`, seen, []) } }
  await all('start')
  await p.press(SAY.paste, '#half-a'); await all('paste', [305, 320, 768, 1360]); await p.press(SAY.cancel, '#half-a')
  await p.page.file('#file-b', path.join(folder, 'old.xls')); await p.js(`await until(() => $('#half-b .error'))`); await all('wrong file', [305, 320, 768])
  await p.file('a', path.join(folder, 'staff.xlsx')); await p.file('b', path.join(folder, 'bank.csv')); await all('two files', [305, 320, 768, 1360]); await p.press('#open-columns'); await all('columns')
  await p.compare(); await all('own lists', [305, 320, 768, 1360]); await p.open({ fresh: true })
  await p.press(SAY.example); await p.result(); await all('question')
  for (const group of ['same', 'a', 'b']) { await p.group(group); await all(group) }
  await p.touch(`$('[id^="find-b-"]')`, 'match by hand'); await p.js(`await until(() => $('button.hit, .hit'), 'rows to choose from')`); await all('by hand', [305, 320, 768, 1360]); await p.press('#hand-close')
  await p.group('same'); await p.press('#part-differs'); await all('what differs'); await p.press('#open-ties'); await all('which columns', [305, 320, 768, 1360])
  await p.group('look'); await p.answerAll(); await all('no more questions', [305, 320, 768, 1360])
  await p.open({ fresh: true }); await p.press('#example-n'); await p.result(); await all('invoices', [305, 320, 768, 1360])
  await p.open({ fresh: true }); await p.pasted(['Khalid Yousef Al-Shammari', 'Priya Menon'], [['Name', 'Department'], ...['Stock', 'Sales', 'Repairs'].map(d => ['خالد يوسف الشمري', d]), ['Priya Menon', 'Sales']]); await all('several rows on one tile')
}
await run(parts)
