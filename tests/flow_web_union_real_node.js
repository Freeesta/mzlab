// Runs flow/lazy/flow-web-union.js with the real `ident` and `lr_union` case of the workers (feat-worker.js, rust-worker.js: cut out of their source) over the real flowtab and rotte .wasm
// (wasm-bindgen --target nodejs); prints the answer shape of the worker and what the step kept as JSON; see tests/test_flow_web_union_real_js.py.
// usage: node flow_web_union_real_node.js <repo root> <flowtab pkg dir> <rotte pkg dir> <params json> <table.mzfeat>...
const fs = require("fs");
const path = require("path");
const [root, tabDir, rotteDir, paramsJson, ...files] = process.argv.slice(2);
const flowtab = require(path.join(tabDir, "mzlab_feat_wasm.js")), rotteMod = require(path.join(rotteDir, "mzlab_rotte_wasm.js"));
const pool = require("./real_pool.js")(root, flowtab);
const src = fs.readFileSync(path.join(root, "mzlab/web/rust-worker.js"), "utf8");
const m = /case "lr_union": return (\{ info: \(await rotte\(\)\)\.union_tables\(m\.body \|\| ""\) \});/.exec(src);
if (!m) throw new Error("rust-worker.js: lr_union not found");
const Async = Object.getPrototypeOf(async function () {}).constructor;
const lrUnion = new Async("rotte", "m", "return " + m[1]);
const log = { answerKeys: [], infoType: null, files: {}, remembered: [], calls: [] };
const tabs = files.map(f => ({ name: path.basename(f), key: path.basename(f), read: async () => new Uint8Array(fs.readFileSync(f)) }));
globalThis.FLOW = {
  refs: (_, port) => (port === "table" ? files : []), defaults: () => JSON.parse(paramsJson), stepOf: () => ({}), webMsn: { keep: async () => {} },
  runners: { web: { kit: { getPool: async () => pool } } },
  liveJobs: { job: () => "job", sha: async s => "sha:" + s, recall: async () => null, remember: async (p, key) => { log.remembered.push(key); }, tableOf: async (x, p, inst, port, k) => tabs[k], detached: async (x, spec, inst, fn) => fn() },
};
globalThis.MZLAB_RUST_READY = Promise.resolve({ rpc: async msg => { const a = await lrUnion(async () => rotteMod, msg); log.answerKeys = Object.keys(a); log.infoType = typeof a.info; return a; } });
new Function(fs.readFileSync(path.join(root, "flow/lazy/flow-web-union.js"), "utf8")).call(globalThis);
const x = { files: new Map(), S: { reg: {} }, call: async n => { log.calls.push(n); } };
(async () => {
  let error = null;
  try { await globalThis.FLOW.webUnion.run(x, { key: "spec" }, { id: "u", params: {} }); } catch (e) { error = { key: e.key || null, message: String(e.message || e) }; }
  log.files = Object.fromEntries([...x.files]);
  process.stdout.write(JSON.stringify({ ...log, error }));
})();
