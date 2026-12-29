// The one door to the engine. Runs in a page, in a worker and in Node.
//   const ask = await openEngine(fetch("lists_engine.wasm"));      // or the bytes of the file
//   ask({op: "pair", kind: "person", a: "...", b: "..."})          // see src/api.rs for all questions
export async function openEngine(source) {
  const s = await source;
  const { instance } = s instanceof Response ? await WebAssembly.instantiateStreaming(s) : await WebAssembly.instantiate(s);
  const { memory, room, run, answer_at } = instance.exports;
  return question => {
    const q = new TextEncoder().encode(JSON.stringify(question));
    const at = room(q.length);          // may move the memory, so memory.buffer is read afterwards
    new Uint8Array(memory.buffer, at, q.length).set(q);
    const n = run();
    return JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, answer_at(), n)));
  };
}
