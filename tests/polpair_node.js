// Runs `cross_polarity` of the table .wasm (crates/mzlab-feat-table-wasm, wasm-bindgen --target nodejs) on two .mzfeat read from disk by offset, as
// the worker reads them from OPFS, and prints the polpair/1 text (see tests/test_polpair_wasm.py).
// usage: node polpair_node.js <pkg dir> <params json> <pos.mzfeat> <neg.mzfeat>
const fs = require("fs");
const path = require("path");
const [pkg, params, pos, neg] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_feat_table_wasm.js"));
const reader = f => { const b = fs.readFileSync(f); return [(_, off, len) => new Uint8Array(b.subarray(off, off + len)), b.length]; };
const [rp, sp] = reader(pos), [rn, sn] = reader(neg);
try {
  process.stdout.write(w.cross_polarity(rp, sp, rn, sn, params));
} catch (e) {
  process.stderr.write(String(e && e.message || e) + "\n");
  process.exit(1);
}
