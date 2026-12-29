// The engine, one question after the other. It has no way out: the rules of the page hold here too.
let engine, last = Promise.resolve()
onmessage = ({ data }) => { last = last.then(() => work(data)) }
async function work({ wasm, id, question }) {
  try {
    if (wasm) { engine = (await WebAssembly.instantiate(wasm)).instance.exports; return }
    const text = new TextEncoder().encode(JSON.stringify(question)), at = engine.room(text.length)
    new Uint8Array(engine.memory.buffer, at, text.length).set(text)
    const size = engine.run()
    postMessage({ id, answer: JSON.parse(new TextDecoder().decode(new Uint8Array(engine.memory.buffer, engine.answer_at(), size))) })
  } catch (error) { postMessage({ id, error: String(error?.message ?? error) }) }
}
