// Prints one series of the instrument log as the site reads it (`registroDi` of rust-nativo.js): `chromatogram(h, 0, id)` of the `thermo` readers module
// (wasm-bindgen --target nodejs) over the bytes of a .raw; see tests/test_raw_log_wasm.py. Prints `ERROR <text>` when the module refuses.
// usage: node raw_log_wasm_node.js <pkg dir> <file.raw> <series id>
const fs = require("fs");
const path = require("path");
const t = require(path.join(process.argv[2], "mzlab_lettori_wasm.js"));
const bytes = fs.readFileSync(process.argv[3]);
const read = (i, off, len) => new Uint8Array(bytes.buffer, bytes.byteOffset + off, len);
try {
  const h = t.open([path.basename(process.argv[3])], new Float64Array([bytes.length]), read);
  process.stdout.write(t.chromatogram(h, 0, process.argv[4]));
} catch (e) { process.stdout.write("ERROR " + String(e)); }
