// Runs flow/lazy/flow-web-union.js (the page runner of features.union) against a mock of the page and prints what it asked of the workers as JSON;
// see tests/test_flow_web_union_js.py. usage: node flow_web_union_node.js <repo root> <rpc answer json>
const fs = require("fs");
const path = require("path");
const root = process.argv[2], answer = JSON.parse(process.argv[3]), listName = process.argv[4];   // listName: the second series is the target list file:<listName>
const realPool = require("./real_pool.js");
const log = { ident: [], rpc: [], files: {}, calls: [], remembered: [] };
const tabs = [{ name: "a.mzfeat", key: "ka", read: async () => new Uint8Array([1, 2]) }, { name: "view-0123456789abcdef.mzfeat", key: "kb", read: async () => new Uint8Array([3]) }];
const flowtab = {
  flow_table_polarity: bytes => { log.ident.push({ mod: "flowtab", op: "flow_table_polarity", table: Array.from(bytes) }); return bytes.length === 2 ? -1 : 1; },
  flow_series_csv: (bytes, aligned, pols, k) => { log.ident.push({ mod: "flowtab", op: "flow_series_csv", table: Array.from(bytes), aligned, pols, k }); return "id,mz,rt\ncsv-of-" + bytes.length + "\n"; },
  flow_union_log: (doc, names, pols) => { log.ident.push({ mod: "flowtab", op: "flow_union_log", doc, names: names.split("\n"), pols }); return doc; },
};
const pool = realPool(root, flowtab);   // the real `ident` and the real op of feat-worker.js over a mock of the .wasm
globalThis.FLOW = {
  refs: (_, port) => (port === "table" ? ["file:a", listName ? "file:" + listName : "file:b"] : []), defaults: () => ({ da: 0.5, polarity: "any" }), stepOf: () => ({}),
  webMsn: { keep: async () => {} },
  runners: { web: { kit: { getPool: async () => pool } } },
  liveJobs: {
    job: () => "job", sha: async s => "sha:" + s, recall: async () => null, remember: async (p, key) => { log.remembered.push(key); },
    tableOf: async (x, p, inst, port, k) => (listName && k === 1 ? null : tabs[k]), detached: async (x, spec, inst, fn) => fn(),
  },
};
globalThis.MZLAB_RUST_READY = Promise.resolve({ rpc: async m => { log.rpc.push(m); return answer; } });
new Function(fs.readFileSync(path.join(root, "flow/lazy/flow-web-union.js"), "utf8")).call(globalThis);
const x = { files: new Map(), S: { reg: {}, samplesJson: listName ? { [listName]: "id,mz,rt\nM1,100,1\n" } : undefined }, call: async (n) => { log.calls.push(n); } };
(async () => {
  let error = null;
  try { await globalThis.FLOW.webUnion.run(x, { key: "spec" }, { id: "u", params: { da: 0.3 } }); } catch (e) { error = { key: e.key || null, message: String(e.message || e), params: e.params || null }; }
  log.files = Object.fromEntries([...x.files].map(([k, v]) => [k, v]));
  process.stdout.write(JSON.stringify({ ...log, error }));
})();
