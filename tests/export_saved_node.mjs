// Desktop export notice (crates/mzlab-desktop/shim/export-saved.js) with a fake Tauri: the engine's `export-saved` event reaches the notice with the names, and «Show in folder» asks the engine to reveal.
// See tests/test_export_saved.py.
const calls = [], listeners = {};
globalThis.window = {};
const tau = { core: { invoke: async (c, a) => { calls.push([c, a.id]); } }, event: { listen: (n, f) => { listeners[n] = f; } } };
const E = await import("../crates/mzlab-desktop/shim/export-saved.js");
const shown = [];
E.mount(tau, (p, reveal) => { shown.push(p); reveal(); });
listeners["export-saved"]({ payload: { ok: true, name: "fig.png", folder: "Downloads", id: 5 } });
listeners["export-saved"]({ payload: { ok: false, name: "t.csv", folder: "Downloads", id: 5 } });
await new Promise(r => setTimeout(r, 0));
E.mount(null);
console.log(JSON.stringify({ shown, calls }));
process.exit(0);
