// Every word that a stranger reads: both languages complete, the same numbers in both, links that lead somewhere, no promise we cannot keep.   node page/test/texts.mjs
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { NAME, SAY } from './person.mjs'
const root = fileURLToPath(new URL('../../', import.meta.url)), read = name => readFileSync(root + name, 'utf8'); let good = 0, bad = 0
const ok = (what, is, want = true) => { if (JSON.stringify(is) === JSON.stringify(want)) good++; else { bad++; console.log(`WRONG ${what}: ${JSON.stringify(is)?.slice(0, 600)}`) } }
const list = (what, faults) => ok(what, [...new Set(faults)], []), arabic = /[\u0621-\u064a]/, latinWord = /[A-Za-z]{2,}/

// ---- the words of the page
const all = []; (function walk(x, way) { if (Array.isArray(x)) x.forEach((y, i) => walk(y, `${way}.${i}`)); else if (x && typeof x === 'object') { if ('en' in x || 'ar' in x) all.push([way, x]); else for (const [k, y] of Object.entries(x)) walk(y, way ? `${way}.${k}` : k) } })(SAY, '')
const text = (w, lang, n) => { const it = w[lang]; return [].concat(typeof it === 'function' ? it(...n) : it).join(' ') }, OWN = [71, 82, 93, 64]
const swapped = way => way === 'language'
list('both languages are there', all.filter(([, w]) => !text(w, 'en', OWN).trim() || !text(w, 'ar', OWN).trim()).map(([way]) => way))
list('Arabic is Arabic', all.filter(([way, w]) => !swapped(way) && typeof w.ar !== 'function' && !arabic.test(text(w, 'ar', OWN))).map(([way]) => way))
list('English has no Arabic letter', all.filter(([way, w]) => !swapped(way) && arabic.test(text(w, 'en', OWN))).map(([way]) => way))
list('the same values stand in both sentences', all.filter(([, w]) => typeof w.en !== typeof w.ar || typeof w.en === 'function' && OWN.slice(0, Math.max(w.en.length, w.ar.length)).some(v => text(w, 'en', OWN).includes(v) !== text(w, 'ar', OWN).includes(v))).map(([way]) => way))
list('the same numbers stand in both sentences', all.filter(([, w]) => String(digits(text(w, 'en', OWN))) !== String(digits(text(w, 'ar', OWN)))).map(([way, w]) => `${way}: ${digits(text(w, 'en', OWN))} / ${digits(text(w, 'ar', OWN))}`))
for (const n of [0, 1, 2, 3, 11, 100]) list(`no gap in a sentence with ${n}`, all.filter(([, w]) => ['en', 'ar'].some(lang => /undefined|NaN|\bnull\b|  /.test(text(w, lang, [n, n, n, n])))).map(([way]) => way))
function digits(t) { return (t.replace(/(\d),(?=\d{3})/g, '$1').match(/\d+(\.\d+)?/g) ?? []).map(Number).filter(n => n !== 1).sort((a, b) => a - b) }
for (const [n, where] of [['13 of them', 0], ['5,857', 0], ['13,890', 0], ['11,100', 0], ['8 in 100', 1], ['150', 2], ['chatbot', 2]]) ok(`the honest number ${n} stands on the page`, text(SAY.trustPoints[where], 'en', []).includes(n))
for (const kind of ['person', 'company', 'code']) ok(`yes and no in Arabic: ${kind}`, [/^نعم/.test(SAY.yes[kind].ar), /^لا/.test(SAY.no[kind].ar), /^Yes/.test(SAY.yes[kind].en), /^No/.test(SAY.no[kind].en), SAY.no[kind].ar.includes(SAY.yes[kind].ar.replace(/^نعم، /, ''))], [true, true, true, true, false])
const src = readdirSync(root + 'page/src').filter(f => /\.(js|css|html)$/.test(f)); list('the name stands in one place only', src.filter(f => f !== 'words.js' && (read('page/src/' + f).includes(NAME.en) || new RegExp(`(?<![\\u0621-\\u064a])${NAME.ar}(?![\\u0621-\\u064a])`).test(read('page/src/' + f)))))

// ---- the first pages
const files = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard'], { cwd: root, encoding: 'utf8' }).split('\n').filter(f => f && existsSync(root + f)), papers = files.filter(f => f.endsWith('.md')), TWINS = [['README.md', 'README.ar.md'], ['docs/how-it-decides.md', 'docs/how-it-decides.ar.md']]
for (const f of papers) {
  const body = read(f), links = [...body.matchAll(/\]\(([^)\s]+)\)/g)].map(m => m[1])
  list(`${f}: every link leads to a file`, links.filter(l => !/^(https?:|#|mailto:|\.\.\/\.\.\/(issues|security))/.test(l)).filter(l => !existsSync(path.join(root, path.dirname(f), l.split('#')[0]))))
  list(`${f}: every picture is described`, [...body.matchAll(/!\[([^\]]*)\]/g)].filter(m => m[1].length < 40).map(m => m[0]))
}
for (const [en, ar] of TWINS) {
  const [a, b] = [read(en), read(ar)], shape = t => [...t.matchAll(/^(#+ |\||\d\. |- |!\[|```)/gm)].map(m => m[1].trim()).join('')
  ok(`${en} and ${ar} have the same build`, shape(a) === shape(b) || [shape(a), shape(b)]); const plain = t => t.replace(/https?:\S+|`[^`]*`|\]\([^)]*\)/g, ''); ok(`${en} and ${ar}: the same numbers`, String(digits(plain(b))) === String(digits(plain(a))) || [digits(plain(a)).filter(n => !digits(plain(b)).includes(n)), digits(plain(b)).filter(n => !digits(plain(a)).includes(n))])
  ok(`${ar} runs from right to left`, b.trimStart().startsWith('<div dir="rtl">')); if (en === 'README.md') ok('the name stands in both', [a.includes('# ' + NAME.en), b.includes('# ' + NAME.ar)], [true, true])
}
for (const n of ['5,857', '**13**', '8,310', '5,844', '1,799', '667', '5,009', '**18**', '4,991', '725', '284', '297', '177']) ok(`README.md holds the number of the last test ${n}`, read('README.md').includes(n))
ok('the page asks for 20,000 rows at most, and the first page says the same', [/MOST = 20_000/.test(read('page/src/app.js')) || /20_000/.test(read('page/lib/table.ts')), /20,000 rows/.test(read('README.md'))], [true, true])

// ---- what must not stand anywhere
const shown = [...papers.map(f => [f, read(f)]), ...all.flatMap(([way, w]) => ['en', 'ar'].map(lang => [`${way} (${lang})`, text(w, lang, OWN)]))]
list('no promise that nobody can keep', shown.filter(([, t]) => /better than (an? )?(ai|chatbots?)\b|finds everyone(?!\.)|100 ?%|guarantee|never wrong|أفضل من الذكاء|بنسبة 100|مضمون/i.test(t.replace(/does not find everyone/gi, ''))).map(([f]) => f))
const AI = /\b(chatgpt|openai|gpt-?\d|claude|anthropic|gemini|copilot|cursor|llm|language models?|AI tools?)\b|الذكاء الاصطناعي/i
list('about AI only the one general line', shown.flatMap(([f, t]) => t.split(/(?<=[.!?])\s+|\n/).filter(s => AI.test(s) && !/^\W*AI tools helped in the process\.$|استُعين بأدوات الذكاء الاصطناعي|ساعدت أدوات الذكاء الاصطناعي/.test(s.trim())).map(s => `${f}: ${s.slice(0, 80)}`)))
list('no pictograms', shown.filter(([, t]) => /\p{Extended_Pictographic}/u.test(t.replace(/[©®™]/g, ''))).map(([f]) => f))
const code = files.filter(f => /\.(js|mjs|ts|rs|py|sh|yml|html|css|swift|md|txt|tsv|toml)$/.test(f) && !f.startsWith('engine/data/') && statSync(root + f).size < 2e6 && f !== 'page/test/texts.mjs')
list('no path of a private computer', code.filter(f => /\/Users\/[a-z]|\/home\/[a-z]+\//.test(read(f))))
// Numbers of phones only from ranges kept for fiction. The rules of the matcher may use 05000000xx and the like, they belong to its unit tests.
const outside = code.filter(f => !f.startsWith('engine/'))
list('phone numbers belong to nobody', outside.flatMap(f => [...read(f).replace(/[\u0660-\u0669]/g, d => String(d.charCodeAt(0) & 15)).matchAll(/(?<![\w.,#-])(\+|00)?\(?\d[\d ()-]{7,16}\d(?![\w,-])/g)].filter(([t]) => { const d = t.replace(/\D/g, '').replace(/^00/, ''); return /^(966|0)5\d{8}$/.test(d) || /^(44|0)7\d{9}$/.test(d) && !/^(44|0)7700900\d{3}$/.test(d) || /^1?\d{10}$/.test(d) && /^[+(]/.test(t) && !/^1?20255501\d\d$/.test(d) }).map(([t]) => `${f}: ${t}`)).slice(0, 12))
const rest = iban => [...(iban.slice(4) + iban.slice(0, 4))].reduce((r, c) => Number(String(r) + parseInt(c, 36)) % 97, 0)
list('no bank account that could be real', code.flatMap(f => [...read(f).matchAll(/\b[A-Z]{2}\d{2}(?: ?[A-Z0-9]{4}){3,7}(?: ?[A-Z0-9]{1,3})?\b/g)].map(m => m[0].replace(/ /g, '')).filter(i => /^(SA.{22}|AE.{21}|GB.{20}|DE.{20}|EG.{27}|KW.{28}|BH.{20}|QA.{27}|JO.{28}|FR.{25})$/.test(i) && rest(i) === 1).map(i => `${f}: ${i}`)))
const flows = files.filter(f => f.startsWith('.github/workflows/')); list('every foreign step is fixed to a full commit number', flows.flatMap(f => [...read(f).matchAll(/uses: *(\S+)/g)].map(m => m[1]).filter(u => !/^\.\//.test(u) && !/@[0-9a-f]{40}$/.test(u))))
console.log(`${good} good, ${bad} wrong: words and papers`); process.exit(bad ? 1 : 0)
