// Prints the inclusion list the browser makes for export.inclusion with a table and its samples: flow_inclusion of the interp .wasm (what flow-web-inclusion.js does;
// wasm-bindgen --target nodejs); see tests/test_inclusion_blank_wasm.py.
// usage: node inclusion_blank_node.js <interp pkg dir> <params json> <products> <table> <samples>
const fs = require("fs");
const path = require("path");
const m = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const read = f => new Uint8Array(fs.readFileSync(f));
process.stdout.write(m.flow_inclusion(process.argv[3], read(process.argv[4]), read(process.argv[5]), read(process.argv[6])));
