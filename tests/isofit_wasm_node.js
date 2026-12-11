// Runs `iso_fit` of the library .wasm (mzlab-lib-wasm, wasm-bindgen --target nodejs) on one request and prints {s: text} or {e: error text}; see tests/test_iso_fit_wasm.py.
// usage: node isofit_wasm_node.js <pkg dir> <request.json file>
const fs = require("fs");
const path = require("path");
const { iso_fit } = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));
let out;
try { out = { s: iso_fit(fs.readFileSync(process.argv[3], "utf8")) }; } catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
