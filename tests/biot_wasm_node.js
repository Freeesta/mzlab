// Prints the answer of tp_biot of the mzlab-feat-wasm .wasm (wasm-bindgen --target nodejs) for one request JSON; an error goes to stderr as the error JSON with exit 1.
// usage: node biot_wasm_node.js <pkg dir> <request json> (see tests/test_biot_wasm.py)
const path = require("path");
const [pkg, request] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_feat_wasm.js"));
try {
  process.stdout.write(w.tp_biot(request));
} catch (e) {
  process.stderr.write(String(e));
  process.exit(1);
}
