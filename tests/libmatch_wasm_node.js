// Runs `MatchSet.matchText` of the library .wasm (mzlab-lib-wasm, wasm-bindgen --target nodejs) on .mzlib files and one request; prints {s: text} or {e: error text}; see tests/test_libmatch_wasm.py.
// usage: node libmatch_wasm_node.js <pkg dir> <request.json file> <library.mzlib>...
const fs = require("fs");
const path = require("path");
const { MatchSet } = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));
let out;
try {
  const files = process.argv.slice(4).map(f => fs.readFileSync(f));
  const readers = files.map(b => (off, len) => new Uint8Array(b.subarray(off, off + len)));
  const set = MatchSet.open(readers, Float64Array.from(files, b => b.length), 1 << 24);
  out = { s: set.matchText(fs.readFileSync(process.argv[3], "utf8")) };
} catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
