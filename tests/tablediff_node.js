// Runs `table_diff` of the table .wasm (crates/mzlab-feat-table-wasm, wasm-bindgen --target nodejs) on two .mzfeat read from disk by offset, as
// the worker reads them from OPFS, and prints the tablediff/1 text or its CSV (see tests/test_tablediff_wasm.py).
// usage: node tablediff_node.js <pkg dir> <params json> <samples file or ""> <json|csv> <a.mzfeat> <b.mzfeat>
const fs = require("fs");
const path = require("path");
const [pkg, params, samples, format, a, b] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_feat_table_wasm.js"));
const reader = f => { const d = fs.readFileSync(f); return [(_, off, len) => new Uint8Array(d.subarray(off, off + len)), d.length]; };
const [ra, sa] = reader(a), [rb, sb] = reader(b);
const s = samples ? fs.readFileSync(samples, "utf8") : "";
try {
  process.stdout.write(w.table_diff(ra, sa, rb, sb, params, s, format === "csv"));
} catch (e) {
  process.stderr.write(String(e && e.message || e) + "\n");
  process.exit(1);
}
