// Runs complete_index of the libraries .wasm (wasm-bindgen --target nodejs) on a slim .mzlib and writes the completed file; see tests/test_librerie_slim_wasm.py.
// usage: node slim_wasm_node.js <pkg dir> <slim.mzlib> <out.mzlib>
const fs = require("fs");
const path = require("path");
const w = require(path.join(process.argv[2], "mzlab_lib_wasm.js"));

// a growing file the engine reads and writes by offset (what the worker gives it: an OPFS handle or memory)
function mem(initial) {
  let buf = Buffer.alloc(Math.max(1 << 20, initial ? initial.length : 0)), size = 0;
  if (initial) { initial.copy(buf); size = initial.length; }
  return {
    read: (off, len) => new Uint8Array(buf.subarray(off, off + len)),
    write: (off, bytes) => {
      const end = off + bytes.length;
      if (end > buf.length) { const g = Buffer.alloc(Math.max(end, buf.length * 2)); buf.copy(g, 0, 0, size); buf = g; }
      buf.set(bytes, off); size = Math.max(size, end);
    },
    get bytes() { return buf.subarray(0, size); },
  };
}
const slim = fs.readFileSync(process.argv[3]);
const main = mem(slim), scratch = mem();
const t0 = process.hrtime.bigint();
const r = JSON.parse(w.complete_index(slim.length, main.read, main.write, scratch.read, scratch.write));
const ms = Number((process.hrtime.bigint() - t0) / 1000000n);
fs.writeFileSync(process.argv[4], main.bytes);
// a complete file is left alone
const again = JSON.parse(w.complete_index(main.bytes.length, main.read, main.write, scratch.read, scratch.write));
process.stdout.write(JSON.stringify({ ...r, again: again.added, ms }));
