// Pictures of every state for the eye, both languages, wide and narrow, light and dark.   node page/test/look.mjs FOLDER [browser] [part of a name]
import { mkdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { SAY, run } from './person.mjs'
const [out, kind = 'chrome', only] = process.argv.slice(2), parts = {}
if (!out) { console.error('node page/test/look.mjs FOLDER [browser] [part of a name]'); process.exit(2) }
mkdirSync(out, { recursive: true })
for (const lang of ['en', 'ar']) for (const [size, w, h, touch] of [['wide', 1360, 880, false], ['phone', 390, 844, true]]) for (const dark of [false, true]) {
  const name = `${lang}-${size}-${dark ? 'dark' : 'light'}`
  parts[name] = async ({ person }) => {
    const p = await person({ lang, w, h, touch, dark, dpr: touch ? 2 : 1 }), take = async state => writeFileSync(path.join(out, `${name}-${state}.png`), await p.page.picture({ whole: true }))
    await take('1-start'); await p.press(SAY.example); await p.result(); await take('2-question')
    for (const [i, group] of ['same', 'a', 'b'].entries()) { await p.group(group); await take(`${i + 3}-${group}`) }
  }
}
await run(parts, { kind, only })
