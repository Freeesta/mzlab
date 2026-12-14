// Runs `spectrum_residual` of the library .wasm (mzlab-lib-wasm, wasm-bindgen --target nodejs) on one request and prints {s: text} or {e: error text}; see tests/test_spectrum_residual_wasm.py.
// usage: node specresid_wasm_node.js <pkg dir> <params.json file> <sides.json file>
const fs = require("fs");
const path = require("path");
const { spectrum_residual } = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));
let out;
try { out = { s: spectrum_residual(fs.readFileSync(process.argv[3], "utf8"), fs.readFileSync(process.argv[4], "utf8")) }; } catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
