// Prints the CSV the browser makes for chrom.uv_peaks (flow_uv_peaks of the flowtab .wasm over the mzML files; wasm-bindgen --target nodejs), or the error text;
// see tests/test_mzml_dad_terms_wasm.py. usage: node flowtab_uv_node.js <flowtab pkg dir> <params json> <file.mzML>...
const fs = require("fs");
const path = require("path");
const tab = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const files = process.argv.slice(4);
const bytes = files.map(f => fs.readFileSync(f));
const manifest = JSON.stringify(files.map((f, i) => ({ name: path.basename(f), len: bytes[i].length })));
try {
  process.stdout.write(JSON.stringify({ csv: tab.flow_uv_peaks(process.argv[3], manifest, (k, at, n) => new Uint8Array(bytes[k].subarray(at, at + n)), 0) }));
} catch (e) {
  process.stdout.write(JSON.stringify({ error: String(e) }));
}
