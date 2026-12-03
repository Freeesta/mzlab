// Prints the formulas/1 text the browser makes for formula.ms1: flow_ms1_rows of the formula .wasm for the one file, then flow_ms1_join (what flow-web-ident.js does;
// wasm-bindgen --target nodejs); see tests/test_formula_neg_multi_wasm.py.
// usage: node formula_ms1_wasm_node.js <formula pkg dir> <params json> <features.csv> <file.mzML>
const fs = require("fs");
const path = require("path");
const w = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const [params, csv, mzml] = [process.argv[3], process.argv[4], process.argv[5]];
const file = fs.readFileSync(mzml);   // the page reads the file by blocks: read(k, offset, length) -> Uint8Array
const rows = w.flow_ms1_rows(params, new Uint8Array(fs.readFileSync(csv)), JSON.stringify([path.basename(mzml)]), 0, (k, at, n) => new Uint8Array(file.subarray(at, at + n)), file.length, 0);
const out = [];
for (const line of rows.split("\n").filter(Boolean)) {
  const at = line.indexOf("\t");
  out[Number(line.slice(0, at))] = line.slice(at + 1);
}
process.stdout.write(w.flow_ms1_join(out.join("\n")));
