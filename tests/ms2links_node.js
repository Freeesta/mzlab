// Prints the ms2links/1 text the browser makes for features.ms2_link: `ms2_link` of the hr .wasm (wasm-bindgen --target nodejs) over the .mzidx of the files, as
// flow-web-ms2links.js does through the pool; with --decide, the text `ms2_decide` makes. See tests/test_ms2links_wasm.py.
// usage: node ms2links_node.js <pkg dir> <params json> <table.mzfeat> <decisions.json|-> <name=file.mzidx>...
//        node ms2links_node.js <pkg dir> --decide <before.json|-> <decision json>
const fs = require("fs");
const path = require("path");
const m = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const bytes = f => (f === "-" ? new Uint8Array(0) : new Uint8Array(fs.readFileSync(f)));
if (process.argv[3] === "--decide") {
  process.stdout.write(m.ms2_decide(bytes(process.argv[4]), process.argv[5]));
} else {
  const pairs = process.argv.slice(6).map(a => a.split("="));
  const idx = pairs.map(p => new Uint8Array(fs.readFileSync(p[1])));
  const read = (k, off, len) => idx[k].subarray(off, off + len);
  try {
    process.stdout.write(m.ms2_link(read, idx.map(b => b.length), JSON.stringify(pairs.map(p => p[0])), bytes(process.argv[4]), bytes(process.argv[5]), process.argv[3]));
  } catch (e) {
    process.stderr.write(String(e));
    process.exit(3);
  }
}
