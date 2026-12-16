// Runs `lib_pick` of the library .wasm (mzlab-lib-wasm, wasm-bindgen --target nodejs) on a catalogue and the counts of the open files; prints {s: text} or {e: error text}; see tests/test_libpick_wasm.py.
// usage: node libpick_wasm_node.js <pkg dir> <catalog.json file> <counts.json file>
const fs = require("fs");
const path = require("path");
const { lib_pick } = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));
let out;
try { out = { s: lib_pick(fs.readFileSync(process.argv[3], "utf8"), fs.readFileSync(process.argv[4], "utf8")) }; } catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
