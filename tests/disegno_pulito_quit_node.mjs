// Desktop quit guard of mzlab/web/disegno-pulito.js with a fake Tauri: the guard follows the dirty state, and Cmd+Q on a clean canvas is let through. See tests/test_disegno_pulito.py.
const calls = [], listeners = {};
let ket = '{"mol0":{"atoms":[{"label":"C","location":[0,0,0]}]}}', blank = false;
globalThis.window = {
  I18N: { t: k => k }, addEventListener() {}, removeEventListener() {},
  __TAURI__: {
    core: { invoke: async (c, a) => { calls.push(a && "on" in a ? `${c}:${a.on}` : c); } },
    window: { getCurrentWindow: () => ({ onCloseRequested() {}, destroy: async () => { calls.push("destroy"); } }) },
    event: { listen: (n, f) => { listeners[n] = f; } },
  },
};
const P = await import("../mzlab/web/disegno-pulito.js");
P.mount({ K: () => ({ editor: { struct: () => ({ isBlank: () => blank }) }, getKet: async () => ket }), save: async () => true });
await P.check();                       // drawn, never saved: dirty
await P.markSaved();                   // exported: clean
const out = [calls.slice()];
calls.length = 0;
listeners["quit-requested"]();         // Cmd+Q on a clean canvas
await new Promise(r => setTimeout(r, 50));
out.push(calls.slice());
console.log(JSON.stringify(out));
process.exit(0);
