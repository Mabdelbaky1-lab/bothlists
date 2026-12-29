// One browser without a window, many pages side by side. No package.
//   const b = await browser('chrome'); const p = await b.page({ w: 390, h: 844 }); await p.go(address); await p.js('return 1 + 1'); await b.stop()
// chrome, edge: spoken to directly (DevTools protocol).   firefox: through geckodriver, which lies ready on GitHub's computers.
// webkit: Safari's engine on a Mac, through driver.swift.   Every page has its own memory (localStorage).
import { spawn } from 'node:child_process'
import { existsSync, mkdtempSync, rmSync } from 'node:fs'
import net from 'node:net'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'

export const pause = ms => new Promise(done => setTimeout(done, ms))
const PLACES = {
  chrome: ['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/usr/bin/chromium', 'C:/Program Files/Google/Chrome/Application/chrome.exe'],
  edge: ['/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge', '/usr/bin/microsoft-edge', 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe'],
}
export const KINDS = ['chrome', 'edge', 'firefox', 'webkit']
const wrap = code => `(async()=>{${code}\n})()`
const KEYS = { Backspace: [8, '\ue003'], Tab: [9, '\ue004'], Enter: [13, '\ue007'], Escape: [27, '\ue00c'], ' ': [32, ' '], ArrowDown: [40, '\ue015'], ArrowUp: [38, '\ue013'] }
/** For browsers that cannot press a real key: the same event, sent to the element that has the focus. */
const pressed = key => `const e=document.activeElement||document.body,o={key:${JSON.stringify(key)},code:${JSON.stringify(/^\d$/.test(key) ? 'Digit' + key : key)},bubbles:true,cancelable:true};e.dispatchEvent(new KeyboardEvent('keydown',o));e.dispatchEvent(new KeyboardEvent('keyup',o))`

export function browser(kind = 'chrome') {
  if (!KINDS.includes(kind)) throw new Error(`${kind}: only ${KINDS.join(', ')}`)
  return PLACES[kind] ? straight(kind) : kind === 'firefox' ? firefox() : webkit()
}

async function straight(kind) {
  const program = process.env.BROWSER_PATH || PLACES[kind].find(existsSync)
  if (!program) throw new Error(`${kind} is not on this computer`)
  const profile = mkdtempSync(path.join(tmpdir(), 'bothlists-'))
  const child = spawn(program, ['--headless=new', '--remote-debugging-port=0', '--user-data-dir=' + profile, '--no-first-run', '--no-default-browser-check', '--disable-background-networking',
    '--disable-component-update', '--disable-sync', '--disable-extensions', '--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows',
    '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', ...(process.env.CI ? ['--no-sandbox'] : []), 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] })
  const address = await new Promise((done, fail) => {
    let said = ''
    child.stderr.on('data', data => { said += data; const found = said.match(/ws:\/\/\S+/); if (found) done(found[0]) })
    child.on('exit', () => fail(new Error(`${kind} stopped: ${said.slice(-300)}`)))
    setTimeout(() => fail(new Error(`${kind} does not start`)), 30000).unref()
  })
  const socket = new WebSocket(address); await new Promise(done => { socket.onopen = done })
  let last = 0; const open = new Map(), hear = new Map()
  socket.onmessage = event => {
    const m = JSON.parse(event.data)
    if (m.id) { const [done, fail] = open.get(m.id); open.delete(m.id); m.error ? fail(new Error(m.error.message)) : done(m.result) } else hear.get(m.sessionId)?.(m)
  }
  const send = (method, params = {}, sessionId) => new Promise((done, fail) => { open.set(++last, [done, fail]); socket.send(JSON.stringify({ id: last, method, params, sessionId })) })

  async function page({ w = 1280, h = 800, dpr = 1, touch = false, dark = false, still = true, downloads } = {}) {
    const { browserContextId } = await send('Target.createBrowserContext')
    if (downloads) await send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: downloads, browserContextId })
    const { targetId } = await send('Target.createTarget', { url: 'about:blank', browserContextId, width: w, height: h })
    const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
    const c = (method, params) => send(method, params, sessionId), faults = [], requests = []
    let loaded
    hear.set(sessionId, m => {
      if (m.method === 'Runtime.exceptionThrown') faults.push((m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text).slice(0, 300))
      if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') faults.push('console: ' + m.params.args.map(a => a.description ?? a.value).join(' ').slice(0, 300))
      if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') faults.push(m.params.entry.text.slice(0, 300))
      if (m.method === 'Network.requestWillBeSent') requests.push(m.params.request.url.slice(0, 100))
      if (m.method === 'Page.loadEventFired') loaded?.()
    })
    for (const part of ['Page', 'Runtime', 'Log', 'Network', 'DOM']) await c(part + '.enable')
    const size = async (width, height) => { await c('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: dpr, mobile: touch }) }
    await size(w, h)
    if (touch) await c('Emulation.setTouchEmulationEnabled', { enabled: true })
    await c('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: dark ? 'dark' : 'light' }, { name: 'prefers-reduced-motion', value: still ? 'reduce' : 'no-preference' }] })
    const js = async code => {
      const r = await c('Runtime.evaluate', { expression: wrap(code), awaitPromise: true, returnByValue: true, userGesture: true })
      if (r.exceptionDetails) throw new Error((r.exceptionDetails.exception?.description || r.exceptionDetails.text).slice(0, 600))
      return r.result.value
    }
    return {
      kind, faults, requests, size, js, realKeys: true, direct: c,
      async go(url) { const done = new Promise(r => { loaded = r; setTimeout(r, 15000).unref() }); await c('Page.navigate', { url }); await done },
      async key(key, modifiers = 0) { const text = key.length === 1 ? key : key === 'Enter' ? '\r' : undefined; for (const type of ['keyDown', 'keyUp']) await c('Input.dispatchKeyEvent', { type, key, code: /^\d$/.test(key) ? 'Digit' + key : key, windowsVirtualKeyCode: KEYS[key]?.[0] ?? key.charCodeAt(0), modifiers, ...(type === 'keyDown' && text ? { text } : {}) }) },
      async type(text) { await c('Input.insertText', { text }) },
      async file(selector, ...files) { const { root } = await c('DOM.getDocument'), { nodeId } = await c('DOM.querySelector', { nodeId: root.nodeId, selector }); if (!nodeId) throw new Error('no ' + selector); await c('DOM.setFileInputFiles', { nodeId, files }) },
      async picture({ whole = false, format = 'png', quality } = {}) {
        let clip
        if (whole) { const m = await c('Page.getLayoutMetrics'); clip = { x: 0, y: 0, width: m.cssLayoutViewport.clientWidth, height: Math.ceil(m.cssContentSize.height), scale: 1 } }
        return Buffer.from((await c('Page.captureScreenshot', { format, quality, captureBeyondViewport: whole, clip })).data, 'base64')
      },
      async close() { hear.delete(sessionId); await send('Target.closeTarget', { targetId }).catch(() => {}); await send('Target.disposeBrowserContext', { browserContextId }).catch(() => {}) },
    }
  }
  return {
    kind, page, version: (await send('Browser.getVersion')).product,
    async stop() {
      const gone = new Promise(done => child.once('exit', done)); send('Browser.close').catch(() => {})
      await Promise.race([gone, pause(4000)]); child.kill('SIGKILL')
      for (let i = 0; i < 10; i++) try { rmSync(profile, { recursive: true, force: true }); break } catch { await pause(200) }
    },
  }
}

/** Safari's engine: driver.swift hears one line of JSON for each wish and answers with one. */
async function webkit() {
  const child = spawn('swift', [fileURLToPath(new URL('driver.swift', import.meta.url))], { stdio: ['pipe', 'pipe', 'inherit'] }), open = new Map(); let last = 0, pages = 0
  child.on('exit', code => { for (const [, fail] of open.values()) fail(new Error('driver.swift stopped with ' + code)); open.clear() })
  createInterface({ input: child.stdout }).on('line', line => { const m = JSON.parse(line), [done, fail] = open.get(m.id) ?? []; open.delete(m.id); m.error ? fail?.(new Error(m.error)) : done?.(m.value) })
  const send = (what, more = {}) => new Promise((done, fail) => { open.set(++last, [done, fail]); child.stdin.write(JSON.stringify({ id: last, do: what, ...more }) + '\n') })
  const version = await send('version')
  return {
    kind: 'webkit', version, async stop() { child.stdin.end(); await Promise.race([new Promise(done => child.once('exit', done)), pause(3000)]); child.kill('SIGKILL') },
    async page({ w = 1280, h = 800, dark = false } = {}) {
      const page = ++pages, ask = (what, more) => send(what, { page, ...more }); await ask('page', { w, h, dark })
      const js = async code => JSON.parse(await ask('js', { code: `return JSON.stringify((await ${wrap(code)})??null)` })) ?? undefined
      return {
        kind: 'webkit', faults: [], requests: [], js, realKeys: false, size: (w, h) => ask('size', { w, h }), go: url => ask('go', { url }), key: key => js(pressed(key)),
        async file(selector, ...files) { await ask('file', { files, code: `document.querySelector(${JSON.stringify(selector)}).click()` }) },
        async picture() { return Buffer.from(await ask('picture'), 'base64') }, close: () => ask('close'),
      }
    },
  }
}

/** Firefox has no small windows, so the page stands in a frame of the wanted size (frame.html of serve.mjs). One geckodriver holds one window, so every page gets its own. */
async function firefox() {
  const program = process.env.DRIVER_PATH || path.join(process.env.GECKOWEBDRIVER || '', 'geckodriver'), open = new Set(); let version = 'firefox'
  async function driver() {
    const port = await new Promise(done => { const s = net.createServer().listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => done(port)) }) })
    const child = spawn(program, ['--port', String(port), '--websocket-port', '0', '--log', 'error'], { stdio: ['ignore', 'ignore', 'inherit'] }), root = `http://127.0.0.1:${port}`
    let trouble; child.on('error', error => { trouble = error })
    const ask = async (method, way, body) => {
      const { value } = await (await fetch(root + way, { method, headers: { 'content-type': 'application/json' }, body: method === 'POST' ? JSON.stringify(body || {}) : undefined })).json()
      if (value?.error) throw new Error(`${value.error}: ${String(value.message).slice(0, 500)}`)
      return value
    }
    for (let i = 0; ; i++) try { await ask('GET', '/status'); break } catch (error) { if (trouble || i > 100) throw new Error(`${program} does not answer: ${(trouble ?? error).message}`); await pause(100) }
    return { ask, child }
  }
  return {
    kind: 'firefox', get version() { return version }, async stop() { await Promise.all([...open].map(close => close())) },
    async page({ w = 1280, h = 800, dark = false, still = true } = {}) {
      const { ask, child } = await driver(), close = async () => { open.delete(close); await ask('DELETE', '/session/' + sessionId).catch(() => {}); child.kill() }; let sessionId = 'none', capabilities; open.add(close);
      ({ sessionId, capabilities } = await ask('POST', '/session', { capabilities: { alwaysMatch: { browserName: 'firefox', 'moz:firefoxOptions': { args: ['-headless'], prefs: { 'ui.prefersReducedMotion': still ? 1 : 0, 'layout.css.prefers-color-scheme.content-override': dark ? 0 : 1 } } } } }))
      version = `${capabilities.browserName} ${capabilities.browserVersion}`
      const s = (method, way, body) => ask(method, `/session/${sessionId}${way}`, body); let [fw, fh] = [w, h]
      await s('POST', '/timeouts', { script: 90000, pageLoad: 60000 }); await s('POST', '/window/rect', { width: Math.max(w, 600) + 40, height: h + 160 }).catch(() => {})
      const js = async code => {
        const [good, value] = await s('POST', '/execute/async', { script: `const done=arguments[arguments.length-1];${wrap(code)}.then(v=>done([true,v===undefined?null:v]),e=>done([false,String(e&&e.stack||e)]))`, args: [] })
        if (!good) throw new Error(value)
        return value ?? undefined
      }
      return {
        kind: 'firefox', faults: [], requests: [], js, realKeys: true,
        async size(width, height) { [fw, fh] = [width, height]; await s('POST', '/frame', { id: null }); await s('POST', '/execute/sync', { script: 'document.querySelector("iframe").style.cssText=arguments[0]', args: [`width:${width}px;height:${height}px`] }); await s('POST', '/frame', { id: 0 }) },
        async go(url) { const u = new URL(url); await s('POST', '/frame', { id: null }).catch(() => {}); await s('POST', '/url', { url: `${u.origin}/frame.html?${new URLSearchParams({ w: fw, h: fh, url })}` }); await s('POST', '/frame', { id: 0 }) },
        async key(key) { const value = KEYS[key]?.[1] ?? key; await s('POST', '/actions', { actions: [{ type: 'key', id: 'keys', actions: [{ type: 'keyDown', value }, { type: 'keyUp', value }] }] }) },
        async file(selector, ...files) { const box = await s('POST', '/element', { using: 'css selector', value: selector }); await s('POST', `/element/${Object.values(box)[0]}/value`, { text: files.join('\n') }) },
        async picture() { return Buffer.from(await s('GET', '/screenshot'), 'base64') },
        close,
      }
    },
  }
}
