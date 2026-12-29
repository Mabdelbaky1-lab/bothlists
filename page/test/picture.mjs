// The pictures of the first pages and the preview for sharing, made by the page itself.   node page/test/picture.mjs      ->  docs/
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { NAME, SAY, run } from './person.mjs'
const docs = name => fileURLToPath(new URL('../../docs/' + name, import.meta.url)), parts = {}
for (const lang of ['en', 'ar']) parts[`first page, ${lang}`] = async ({ person }) => {
  const p = await person({ lang, w: 1200, h: 910, dpr: 2 }); await p.press(SAY.example); await p.result(); await p.js('scrollTo(0, 0); document.activeElement.blur()'); await p.page.direct('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 }); await p.js('await rest(400)'); writeFileSync(docs(`picture-${lang}.webp`), await p.page.picture({ format: 'webp', quality: 82 }))
}
parts['preview for sharing'] = async ({ person, ok }) => {
  const p = await person({ w: 1280, h: 640 }); await p.press(SAY.example); await p.result()
  ok('it fits and holds both names', await p.js(`
    const row = (rows, name) => rows.find(r => r.includes(name)), brand = $('.brand svg').cloneNode(true), tile = $('.quest .tile').cloneNode(true), halves = [...tile.querySelectorAll('.half')]
    const fill = (half, name, head, value) => { half.querySelector('.who').replaceChildren(name); const dl = half.querySelector('dl'); dl.innerHTML = '<dt></dt><dd><mark></mark></dd>'; dl.querySelector('dt').textContent = head; dl.querySelector('mark').textContent = value; half.querySelector('.tag .note')?.remove(); half.style.padding = '34px 44px 38px'; half.querySelector('.who').style.fontSize = '44px'; dl.style.cssText = 'font-size:28px;margin-top:14px' }
    fill(halves[0], 'هدى سامي النجار', 'الراتب', '8,200'); fill(halves[1], 'Huda Sami Alnajjar', 'Amount', '8700.00')
    halves.forEach(half => { half.querySelector('.tag').style.fontSize = '24px' })
    const side = (lang, name, title) => { const e = document.createElement('div'); e.lang = lang; e.dir = lang === 'ar' ? 'rtl' : 'ltr'; e.innerHTML = '<p style="font-size:30px;font-weight:600;margin:0 0 4px;display:flex;gap:14px;align-items:center"></p><p style="font-size:62px;font-weight:600;line-height:1.25;margin:0"></p>'; e.children[0].append(name); e.children[1].textContent = title; return e }
    const en = side('en', ${JSON.stringify(NAME.en)}, ${JSON.stringify(SAY.title.en)}), ar = side('ar', ${JSON.stringify(NAME.ar)}, ${JSON.stringify(SAY.title.ar)}); brand.style.cssText = 'width:74px;height:37px'; en.children[0].prepend(brand); ar.children[0].prepend(brand.cloneNode(true))
    const top = document.createElement('div'); top.style.cssText = 'display:flex;justify-content:space-between;margin-bottom:46px'; top.append(en, ar)
    const table = document.createElement('div'); table.className = 'table'; table.style.cssText = 'box-sizing:border-box;width:1280px;height:640px;padding:58px 64px 0'; tile.style.animation = 'none'
    const foot = document.createElement('div'); foot.style.cssText = 'display:flex;justify-content:space-between;margin-top:44px;font-size:25px;opacity:.9'; for (const [lang, text] of [['en', ${JSON.stringify('Same person, another amount. Nothing is sent.')}], ['ar', ${JSON.stringify('الشخص نفسه والمبلغ مختلف. ولا يُرسَل أي شيء.')}]]) { const e = document.createElement('span'); e.lang = lang; e.dir = lang === 'ar' ? 'rtl' : 'ltr'; e.textContent = text; foot.append(e) }
    table.append(top, tile, foot); $('#app').replaceChildren(table); await document.fonts.ready; await rest(200)
    return [document.documentElement.scrollWidth <= 1280, foot.getBoundingClientRect().bottom < 620, text().includes(${JSON.stringify(NAME.en)}) && text().includes(${JSON.stringify(NAME.ar)})]`), [true, true, true])
  writeFileSync(docs('preview.png'), await p.page.picture())
}
await run(parts, { kind: 'chrome', only: process.argv[2] })
