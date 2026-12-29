// The two pages for the web: right head, right language at once, and still nothing that leaves.   node page/test/site.mjs [browser]
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import http from 'node:http'
import { fileURLToPath } from 'node:url'
import { SAY, run } from './person.mjs'
const root = fileURLToPath(new URL('../../', import.meta.url)), ADDRESS = 'https://somebody.github.io/bothlists/'
const parts = {
  async 'the site in English and Arabic'({ ok, browser, kind }) {
    execFileSync(process.execPath, [root + '.github/site.mjs'], { env: { ...process.env, SITE: ADDRESS, OUT: 'dist/site-test' } }); const read = way => readFileSync(`${root}dist/site-test/${way}index.html`, 'utf8'), one = readFileSync(root + 'dist/index.html', 'utf8')
    const body = page => page.slice(page.indexOf('<style>')); for (const [lang, way] of [['en', ''], ['ar', 'ar/']]) {
      const page = read(way), meta = name => page.match(new RegExp(`<meta (?:name|property)="${name}" content="([^"]*)"`))?.[1]; ok(`${lang}: title`, page.match(/<title>([^<]*)/)[1].startsWith(SAY.title[lang])); ok(`${lang}: address`, [page.includes(`rel="canonical" href="${ADDRESS}${way}"`), meta('og:url')], [true, ADDRESS + way])
      ok(`${lang}: description`, meta('description') === meta('og:description') && meta('description').length > 60); ok(`${lang}: picture`, meta('og:image'), ADDRESS + 'preview.png'); ok(`${lang}: below the head nothing is changed`, body(page) === body(one)); ok(`${lang}: the rules are the same`, page.match(/Content-Security-Policy[^>]*>/)[0], one.match(/Content-Security-Policy[^>]*>/)[0])
    }
    const png = readFileSync(root + 'dist/site-test/preview.png'); ok('the preview is 1280 x 640', [png.readUInt32BE(16), png.readUInt32BE(20)], [1280, 640])
    const server = http.createServer((q, a) => { a.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }); a.end(q.url === '/ar/' ? read('ar/') : q.url === '/' ? read('') : '<!doctype html><script>const p=new URLSearchParams(location.search),f=document.createElement("iframe");f.src=p.get("url");document.documentElement.append(f)</script>') }); await new Promise(done => server.listen(0, '127.0.0.1', done))
    try { const p = await browser.page({ w: 1000, h: 700 }); await p.go(`http://127.0.0.1:${server.address().port}/ar/`); ok('a stranger with an English browser sees Arabic at /ar/', await p.js(`for (let i = 0; i < 100 && !document.querySelector('#app h1'); i++) await new Promise(r => setTimeout(r, 30)); return [document.documentElement.dir, document.querySelector('#app h1').innerText]`), ['rtl', SAY.title.ar]); await p.close() } finally { server.closeAllConnections(); server.close() }
  },
}
await run(parts)
