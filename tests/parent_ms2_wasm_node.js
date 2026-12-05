// Runs `parent_ms2` of the engine .wasm (crates/mzlab-wasm, wasm-bindgen --target nodejs) over a file read in blocks through `read(offset, length)`, as the
// engine worker reads the Blob the Flow parent card picked (see tests/test_parent_ms2_wasm.py).  usage: node parent_ms2_wasm_node.js <pkg dir> <file> <name> <scan> [sha256]
// Prints parentms2/1 on standard output; an engine error is its JSON on standard error and exit 1.
const fs = require("fs"), path = require("path");
const [pkg, file, name, scan, sha] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_wasm.js"));
const bytes = fs.readFileSync(file);
const read = (off, len) => new Uint8Array(bytes.buffer, bytes.byteOffset + off, len);
try {
  process.stdout.write(w.parent_ms2(bytes.length, read, name, Number(scan), sha) + "\n");
} catch (e) {
  process.stderr.write(typeof e === "string" ? e : String(e)); process.exit(1);
}
