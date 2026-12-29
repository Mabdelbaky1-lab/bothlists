// Puts the page together into one file, without any package:   node build.mjs   ->   ../dist/index.html
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { stripTypeScriptTypes } from 'node:module'
import { Script } from 'node:vm'
import { gzipSync } from 'node:zlib'
const here = new URL('.', import.meta.url), read = name => readFileSync(new URL(name, here), 'utf8'), bytes = name => readFileSync(new URL(name, here))
const lib = ['groups', 'list-error', 'xml', 'zip', 'decode', 'rows', 'xlsx', 'table'].map(name => {
  const js = stripTypeScriptTypes(read(`lib/${name}.ts`)).replace(/^import .*$/gm, '').replace(/^export (?=(async |default )?(const|function|class|let))/gm, '').replace(/^export .*$/gm, '')
  // every file keeps its own names; only what others need comes out
  const out = [...read(`lib/${name}.ts`).matchAll(/^export (?:async )?(?:const|function\*?|class) (\w+)/gm)].map(m => m[1])
  return `const { ${out.join(', ')} } = (() => {\n${js}\nreturn { ${out.join(', ')} }\n})()`
}).join('\n')
const font = (family, weight, file) => `@font-face{font-family:'${family}';font-weight:${weight};font-display:swap;src:url(data:font/woff2;base64,${bytes('fonts/' + file).toString('base64')}) format('woff2')}`
const style = [font('Plex', 400, 'IBMPlexSans-Regular-Latin1.woff2'), font('Plex', 600, 'IBMPlexSans-SemiBold-Latin1.woff2'), font('Plex Arabic', 400, 'IBMPlexSansArabic-Regular.woff2'), font('Plex Arabic', 600, 'IBMPlexSansArabic-SemiBold.woff2'), read('src/style.css')].join('\n')
const script = '(() => {\n' + [lib, read('src/words.js'), read('src/example.js'), read('src/book.js'), read('src/differ.js'), read('src/app.js')].join('\n') + '\n})()'
const put = (page, mark, text) => { if (!page.includes(mark)) throw new Error('no place for ' + mark); return page.replace(mark, () => text) }
let page = read('src/index.html')
page = put(page, '/*STYLE*/', style)
page = put(page, '/*ENGINE*/', gzipSync(bytes('../engine/web/lists_engine.wasm'), { level: 9 }).toString('base64'))
page = put(page, '/*WORKER*/', read('src/worker.js'))
page = put(page, '/*SCRIPT*/', script)
if (/<\/script/i.test(script)) throw new Error('a script end inside the script')
new Script(script) // a typing mistake stops here and not in the browser
mkdirSync(new URL('../dist/', here), { recursive: true })
writeFileSync(new URL('../dist/index.html', here), page)
console.log('dist/index.html', Math.round(page.length / 1024), 'KB')
