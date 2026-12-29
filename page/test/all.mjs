// Everything, side by side.   node page/test/all.mjs [all|engine|page|browser] [chrome|edge|firefox|webkit|none]
//   engine: the matcher in Rust.   page: words, papers and files, without a browser.   browser: the page in one browser.   all: all of it, and on a Mac also Safari's engine.
import { spawn } from 'node:child_process'
import { existsSync, mkdtempSync, rmSync } from 'node:fs'
import { cpus, tmpdir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { FINISHED } from './serve.mjs'
import { PYTHON } from './person.mjs'
const root = fileURLToPath(new URL('../../', import.meta.url)), [what = 'all', browser = process.env.BROWSER || 'chrome'] = process.argv.slice(2), node = process.execPath, parts = [], mac = process.platform === 'darwin'
const add = (group, name, command, ...args) => { if (what === 'all' || what === group) parts.push({ name, command, args }) }, test = (name, ...args) => [node, 'page/test/' + name, ...args], folder = mkdtempSync(path.join(tmpdir(), 'bothlists-office-'))
if (!['all', 'engine', 'page', 'browser'].includes(what)) { console.error('all, engine, page or browser'); process.exit(2) }
if (what !== 'engine' && !existsSync(FINISHED)) { console.error('No finished page. Run ./check.sh, or: engine/build.sh && node page/build.mjs'); process.exit(1) }
add('engine', 'matcher: rules', 'cargo', 'test', '--release', '--offline', '--quiet', '--manifest-path', 'engine/Cargo.toml')
add('page', 'words and papers', ...test('texts.mjs'))
add('page', 'files of real offices', 'bash', '-c', `"$0" -I page/test/files.py "$2" && "$1" page/test/office.mjs "$2" && "$0" -I page/test/excel.py "$2"/result-*.xlsx`, PYTHON, node, folder)
const kinds = browser === 'none' ? [] : [browser, ...(what === 'all' && mac && browser === 'chrome' ? ['webkit'] : [])]
for (const kind of kinds) {
  for (const [name, file] of [['like a person', 'way.mjs'], ['nothing leaves', 'leaks.mjs'], ['office files', 'office-page.mjs'], ['10,000 rows', 'speed.mjs'], ['every width', 'widths.mjs'], ['the site', 'site.mjs']]) if (kind !== 'webkit' || what === 'browser' || name !== 'the site') add('browser', `${kind}: ${name}`, ...test(file, kind))
}
// The Macs of GitHub need twenty times as long as a Mac on a desk.
const MINUTES = process.env.CI ? 14 : 4
const run = ({ name, command, args }) => new Promise(done => {
  const begin = Date.now(), child = spawn(command, args, { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] }); let said = '', late = false
  const clock = setTimeout(() => { late = true; child.kill() }, MINUTES * 60_000)
  for (const out of [child.stdout, child.stderr]) out.on('data', data => { said += data })
  child.on('error', error => { said += error.message }); child.on('close', code => {
    clearTimeout(clock); const lines = said.split('\n').filter(line => line.trim())
    console.log(`${code === 0 ? 'good ' : 'WRONG'} ${((Date.now() - begin) / 1000).toFixed(1).padStart(6)} s  ${name}`)
    if (late) console.log(`                stopped: longer than ${MINUTES} minutes, ${lines.filter(line => /^good /.test(line)).length} steps were good until then`)
    for (const line of code !== 0 ? lines.filter(line => !/^good /.test(line)).slice(-40) : lines.filter(line => /not run|\bms\b|\d+ right|^\d+ good, 0 wrong/.test(line))) console.log('                ' + line.trim().slice(0, 700))
    done(code === 0)
  })
})
// The slow ones begin. The times of the 10,000 rows are only honest when little else runs, so they stand at the end.
const begin = Date.now(), last = parts.filter(p => p.name.includes('10,000')), queue = parts.filter(p => !last.includes(p)), all = []
await Promise.all(Array.from({ length: Math.max(2, Math.ceil(cpus().length / 3)) }, async () => { while (queue.length) all.push(await run(queue.shift())) })); for (const one of last) all.push(await run(one))
rmSync(folder, { recursive: true, force: true }); const wrong = all.filter(good => !good).length
console.log(`${all.length} parts, ${wrong} wrong, ${Math.round((Date.now() - begin) / 1000)} s`); process.exit(wrong || !all.length ? 1 : 0)
