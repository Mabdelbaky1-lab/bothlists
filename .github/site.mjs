// The finished page as a small site: the same file once in English and once in Arabic, each with its own title, address and picture for sharing.
//   SITE=https://name.github.io/bothlists/ node .github/site.mjs      ->  dist/site (or OUT)
// Nothing in the body changes. Only the head gets lines that search engines and messengers read, and <html> gets its language.
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
const site = process.env.SITE, folder = (process.env.OUT ?? 'dist/site') + '/', root = new URL('../', import.meta.url), at = name => new URL(name, root)
if (!/^https:\/\/[\w.-]+\/([\w.-]+\/)?$/.test(site ?? '')) { console.error('SITE must be the address of the page, with / at the end'); process.exit(2) }
const page = readFileSync(at('dist/index.html'), 'utf8'), { NAME, SAY } = new Function(readFileSync(at('page/src/words.js'), 'utf8') + '\nreturn { NAME, SAY }')()
const safe = text => text.replace(/[&<>"]/g, sign => `&${{ '&': 'amp', '<': 'lt', '>': 'gt', '"': 'quot' }[sign]};`)
const WAY = { en: '', ar: 'ar/' }, swap = (text, what, by) => { if (!what.test(text)) throw new Error('not found in the page: ' + what); return text.replace(what, () => by) }
for (const lang of ['en', 'ar']) {
  const title = safe(`${SAY.title[lang]} · ${NAME[lang]}`), about = safe(SAY.lead[lang]), address = site + WAY[lang], picture = site + 'preview.png'
  const head = `<!-- for search engines and messengers -->
<link rel="canonical" href="${address}">
${Object.entries(WAY).map(([l, way]) => `<link rel="alternate" hreflang="${l}" href="${site + way}">`).join('\n')}
<link rel="alternate" hreflang="x-default" href="${site}">
<meta property="og:type" content="website"><meta property="og:url" content="${address}"><meta property="og:locale" content="${lang === 'ar' ? 'ar_SA' : 'en_GB'}">
<meta property="og:title" content="${title}"><meta property="og:description" content="${about}">
<meta property="og:image" content="${picture}"><meta property="og:image:width" content="1280"><meta property="og:image:height" content="640"><meta name="twitter:card" content="summary_large_image">
<!-- end -->`
  let out = swap(page, /<html lang="en">/, `<html lang="${lang}"${lang === 'ar' ? ' dir="rtl"' : ''} data-lang="${lang}">`)
  out = swap(out, /<title>[^<]*<\/title>/, `<title>${title}</title>\n${head}`)
  out = swap(out, /<meta name="description" content="[^"]*">/, `<meta name="description" content="${about}">`)
  mkdirSync(at(folder + WAY[lang]), { recursive: true }); writeFileSync(at(`${folder}${WAY[lang]}index.html`), out)
}
copyFileSync(at('docs/preview.png'), at(folder + 'preview.png')); writeFileSync(at(folder + '.nojekyll'), '')
writeFileSync(at(folder + 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${Object.values(WAY).map(way => `<url><loc>${site + way}</loc></url>`).join('')}</urlset>\n`)
console.log(folder + ' English, Arabic, preview.png')
