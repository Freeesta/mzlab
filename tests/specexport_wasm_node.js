// Runs `spectrum_export` of the library .wasm (mzlab-lib-wasm, wasm-bindgen --target nodejs) on one request and prints {s: text} or {e: error text}; see tests/test_spectrum_export_wasm.py.
// usage: node specexport_wasm_node.js <pkg dir> <format> <params.json file> <spectrum.json file>
const fs = require("fs");
const path = require("path");
const { spectrum_export } = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));
let out;
try { out = { s: spectrum_export(process.argv[3], fs.readFileSync(process.argv[4], "utf8"), fs.readFileSync(process.argv[5], "utf8")) }; } catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
