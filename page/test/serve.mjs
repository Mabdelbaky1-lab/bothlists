// A small server on this computer for the tests. It hands out the finished page at /page/ (not at the top, as on GitHub) and writes down every question.
// One script is added to the page. It collects faults and catches the file that "Save" writes, because no test may fill the downloads folder.
import http from 'node:http'
import { readFileSync } from 'node:fs'
export const FINISHED = process.env.PAGE || new URL('../../dist/index.html', import.meta.url).pathname
const WATCH = `<script>(()=>{const F=window.__faults=[];
addEventListener('error',e=>F.push('error: '+(e.message||'?')),true);addEventListener('unhandledrejection',e=>F.push('promise: '+(e.reason&&e.reason.message||e.reason)));
addEventListener('securitypolicyviolation',e=>F.push('blocked: '+e.violatedDirective+' '+e.blockedURI));
const make=URL.createObjectURL,click=HTMLAnchorElement.prototype.click;URL.createObjectURL=b=>{const u=make.call(URL,b);(window.__blobs||(window.__blobs=new Map)).set(u,b);return u};
HTMLAnchorElement.prototype.click=function(){if(!this.download)return click.call(this);window.__saved={name:this.download,blob:window.__blobs.get(this.href)}}})()</script>`
const FRAME = `<!doctype html><meta charset="utf-8"><style>body{margin:0}iframe{border:0;display:block}</style><iframe></iframe><script>const p=new URLSearchParams(location.search),f=document.querySelector('iframe');f.style.width=p.get('w')+'px';f.style.height=p.get('h')+'px';f.src=p.get('url')</script>`
export async function serve({ watch = true, add = '' } = {}) {
  const asked = [], page = readFileSync(FINISHED, 'utf8'), rules = /<meta http-equiv="Content-Security-Policy"[^>]*>/
  if (!rules.test(page)) throw new Error('The finished page has no rules against sending (Content-Security-Policy)')
  const given = page.replace(rules, all => all + (watch ? WATCH : '') + add)
  const server = http.createServer((question, answer) => {
    const { pathname } = new URL(question.url, 'http://x'); asked.push(`${question.method} ${question.url}`)
    const say = (code, body) => { answer.writeHead(code, { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store', 'access-control-allow-origin': '*' }); answer.end(body) }
    if (pathname === '/page/') say(200, given); else if (pathname === '/frame.html') say(200, FRAME); else if (pathname === '/empty') say(200, '<!doctype html><title>empty</title>'); else if (pathname === '/favicon.ico') { answer.writeHead(204); answer.end() } else say(404, 'no')
  })
  await new Promise(done => server.listen(0, '127.0.0.1', done)); const root = `http://127.0.0.1:${server.address().port}`
  return { root, page: root + '/page/', asked, stop: () => new Promise(done => { server.closeAllConnections?.(); server.close(done) }) }
}
