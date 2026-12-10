// Prints the massacc/1 text the site makes for «Check calibration» (rust-masscal.js): `mass_accuracy` of the hr .wasm (wasm-bindgen --target nodejs) over one .mzidx with the
// lab list contaminanti.json and the parameters the page sends; see tests/test_masscal_wasm.py. Prints `ERROR ...` when the engine refuses.
// usage: node masscal_wasm_node.js <pkg dir> <params json> <name> <file.mzidx> <contaminanti.json> [method/1 text, as rust-masscal.js gets it from lr_metodo]
const fs = require("fs");
const path = require("path");
const m = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const [params, name, idx, list] = [process.argv[3], process.argv[4], new Uint8Array(fs.readFileSync(process.argv[5])), new Uint8Array(fs.readFileSync(process.argv[6]))];
const method = process.argv[7] || "";
const none = new Uint8Array(0);
try {
  const r = m.mass_accuracy((k, off, len) => idx.subarray(off, off + len), [idx.length], JSON.stringify([[name, "", method]]), none, list, none, () => none, 0, params);
  process.stdout.write(r.json());
} catch (e) { process.stdout.write("ERROR " + String(e)); }
