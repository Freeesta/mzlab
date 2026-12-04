// The browser calls of tp.generate, tp.link@2 and tp.filter@2 (flow-live-jobs.js: tp_generate, tp_link_evidence, tp_link_interp, tp_refilter of the mzlab-feat-wasm .wasm
// built with `interp`, wasm-bindgen --target nodejs) on the work folder a `mzlab-cli flow run` of the same plan left: writes gen.json, lnk.mzfeat and flt.json to OUT.
// usage: node link_biot_wasm_node.js <pkg dir> <rules json> <run dir> <out dir> <recipe text> <name>... (see tests/test_link_biot_wasm.py)
const fs = require("fs");
const path = require("path");
const [pkg, rules, dir, out, recipe, ...names] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_feat_wasm.js"));
const read = (f) => fs.readFileSync(path.join(dir, f));
const text = (f) => read(f).toString("utf8");
const parent = text("parent.json");
const registry = w.tp_generate(fs.readFileSync(rules), parent, "", "{}", [text("out.csv"), text("mine.csv")], []);
const idx = names.map((n) => read(path.join("work", "idx-" + n + ".mzidx")));
const peaks = names.map((n) => new Uint8Array(read(path.join("work", "det-" + n + ".mzfeatf"))));
const indexRead = (k, off, len) => new Uint8Array(idx[k].subarray(off, off + len));
const sizes = idx.map((b) => b.length);
const ev = w.tp_link_evidence(fs.readFileSync(rules), parent, "", registry, read(path.join("work", "gap.mzfeat")), text("samples.json"), recipe, NaN, 0, peaks, indexRead, sizes);
let tp = Buffer.alloc(0);
const write = (off, bytes) => {
  const end = off + bytes.length;
  if (end > tp.length) { const b = Buffer.alloc(end); tp.copy(b); tp = b; }
  Buffer.from(bytes).copy(tp, off);
};
w.tp_link_interp(ev.table(), ev.parent(), ev.registry(), ev.polarity(), "{}", indexRead, sizes, ev.infusion(), write);
fs.writeFileSync(path.join(out, "gen.json"), registry);
fs.writeFileSync(path.join(out, "lnk.mzfeat"), tp);
fs.writeFileSync(path.join(out, "flt.json"), w.tp_refilter(tp, registry, "{}"));
