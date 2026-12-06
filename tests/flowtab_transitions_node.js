// Prints the CSV the browser makes for chrom.transitions: flow_transitions of the flowtab .wasm over the mzML files packed as the page packs them (what flow-web does;
// wasm-bindgen --target nodejs); see tests/test_flowtab_transitions_wasm.py. usage: node flowtab_transitions_node.js <flowtab pkg dir> <params json> <table file> <file.mzML>...
const fs = require("fs");
const path = require("path");
const tab = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const files = process.argv.slice(5);
const bytes = files.map(f => fs.readFileSync(f));
const manifest = JSON.stringify(files.map((f, i) => ({ name: path.basename(f), len: bytes[i].length })));
try {
  process.stdout.write(tab.flow_transitions(process.argv[3], fs.readFileSync(process.argv[4], "utf8"), manifest, (k, at, n) => new Uint8Array(bytes[k].subarray(at, at + n)), 0));
} catch (e) {
  // the engine's error/1 text, so a test can compare its key with the CLI's
  process.stderr.write(String(e));
  process.exit(1);
}
