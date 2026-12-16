// Runs `Finder` of the library .wasm (mzlab-lib-wasm, wasm-bindgen --target nodejs) on text libraries; prints {s: text} or {e: error text}; see tests/test_libfind_wasm.py.
// usage: node libfind_wasm_node.js <pkg dir> <request.json file> <library file>...
const fs = require("fs");
const path = require("path");
const { Finder } = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));
let out;
try {
  const f = new Finder();
  for (const file of process.argv.slice(4)) f.addText(file, fs.readFileSync(file));
  const request = fs.readFileSync(process.argv[3], "utf8"), j = JSON.parse(request);
  out = { s: j.manifest ? f.manifest(j.against || "") : f.find(request) };   // {"manifest": true, "against": "..."}: lib-manifest/1
} catch (x) { out = { e: String(x) }; }
process.stdout.write(JSON.stringify(out));
