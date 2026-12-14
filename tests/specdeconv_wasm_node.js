// Runs `spec_deconv` of the lazy isotope .wasm (mzlab-isofit-wasm, wasm-bindgen --target nodejs) on one request and prints {s: text} or {e: error text}; see tests/test_spec_deconv_wasm.py.
// usage: node specdeconv_wasm_node.js <pkg dir> <request.json file>
const fs = require("fs");
const path = require("path");
const { spec_deconv } = require(path.join(process.argv[2], "mzlab_isofit_wasm.js"));
let out;
try { out = { s: spec_deconv(fs.readFileSync(process.argv[3], "utf8")) }; } catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
