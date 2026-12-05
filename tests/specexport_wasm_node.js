// Runs `spectrum_export` of the library .wasm (mzlab-lib-wasm, wasm-bindgen --target nodejs) on one request and prints {s: text} or {e: error text}; see tests/test_spectrum_export_wasm.py.
// usage: node specexport_wasm_node.js <pkg dir> <format> <params.json file> <spectrum.json file>
//        node specexport_wasm_node.js <pkg dir> --options <analyzers.json file>   (`spectrum_export_options`)
const fs = require("fs");
const path = require("path");
const { spectrum_export, spectrum_export_options } = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));
let out;
try {
  out = { s: process.argv[3] === "--options" ? spectrum_export_options(fs.readFileSync(process.argv[4], "utf8")) : spectrum_export(process.argv[3], fs.readFileSync(process.argv[4], "utf8"), fs.readFileSync(process.argv[5], "utf8")) };
} catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
