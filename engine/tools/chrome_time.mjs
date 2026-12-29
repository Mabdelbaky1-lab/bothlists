// Times the WebAssembly module in Google Chrome without a window.   node tools/chrome_time.mjs FOLDER [FOLDER ...]
import { createServer } from "node:http";
import { readFileSync, mkdtempSync, rmSync } from "node:fs";
import { spawn } from "node:child_process";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
const web = join(dirname(new URL(import.meta.url).pathname), "..", "web"), folders = process.argv.slice(2);
const page = `<!doctype html><meta charset=utf-8><script type=module>
import { openEngine } from "/engine.js";
const send = x => fetch("/result", { method: "POST", body: JSON.stringify(x) });
try {
  const out = { browser: navigator.userAgent.match(/Chrome\\/[\\d.]+/)[0], runs: [] };
  for (let f = 0; f < ${folders.length}; f++) {
    const rows = async n => (await (await fetch("/" + f + "/" + n)).text()).trim().split("\\n").map(l => l.split("\\t"));
    const q = { op: "lists", a: { rows: await rows("a.tsv") }, b: { rows: await rows("b.tsv") } };
    for (let i = 0; i < 3; i++) {
      const t0 = performance.now(), ask = await openEngine(fetch("/lists_engine.wasm")), t1 = performance.now(), r = ask(q), t2 = performance.now();
      out.runs.push({ list: f, rows: r.rows_a, load_ms: Math.round(t1 - t0), match_ms: Math.round(t2 - t1), same: r.same, questions: r.questions });
    }
  }
  send(out);
} catch (e) { send({ error: String(e && e.stack) }); }
</script>`;
const dir = mkdtempSync(join(tmpdir(), "lists-chrome-"));
const server = createServer((q, s) => {
  if (q.url === "/result") { let b = ""; q.on("data", d => b += d).on("end", () => { console.log(JSON.stringify(JSON.parse(b), null, 1).replace(/\n {3,}/g, " ")); s.end(); stop(0); }); return; }
  const m = q.url.match(/^\/(\d+)\/([ab]\.tsv)$/);
  try {
    const [type, body] = q.url === "/" ? ["text/html", page] : m ? ["text/plain", readFileSync(join(folders[+m[1]], m[2]))] : q.url === "/engine.js" ? ["text/javascript", readFileSync(join(web, "engine.js"))] : q.url === "/lists_engine.wasm" ? ["application/wasm", readFileSync(join(web, "lists_engine.wasm"))] : [];
    if (!type) { s.writeHead(404).end(); return; }
    s.writeHead(200, { "content-type": type }).end(body);
  } catch { s.writeHead(404).end(); }
}).listen(0, "127.0.0.1", () => {
  chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--no-first-run", "--disable-extensions", "--user-data-dir=" + dir, `http://127.0.0.1:${server.address().port}/`], { stdio: "ignore" });
});
let chrome;
const stop = code => { chrome?.once("exit", () => { try { rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); } catch {} process.exit(code); }); chrome?.kill(); setTimeout(() => process.exit(code), 4000); };
setTimeout(() => { console.log("no answer after 55 s"); stop(1); }, 55000);
