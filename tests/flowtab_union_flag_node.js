// Prints the target list the browser makes for features.union with blanks and samples wired: the plain list (flowtab_union_node.js) flagged by flow_union_flag of the
// interp .wasm (what flow-web-union.js does; wasm-bindgen --target nodejs); see tests/test_flowtab_union_wasm.py.
// usage: node flowtab_union_flag_node.js <interp pkg dir> <params json> <list.csv> <blanks.mzfeat> <samples.json>
const fs = require("fs");
const path = require("path");
const m = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const read = f => new Uint8Array(fs.readFileSync(f));
process.stdout.write(m.flow_union_flag(process.argv[3], fs.readFileSync(process.argv[4], "utf8"), read(process.argv[5]), read(process.argv[6])));
