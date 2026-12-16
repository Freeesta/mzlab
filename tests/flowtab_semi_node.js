// Prints the JSON the browser makes for quant.semi_estimate: `flow_semi` of the flowtab .wasm (what flow-web-semi.js does; wasm-bindgen --target nodejs); see tests/test_flowtab_semi_wasm.py.
// usage: node flowtab_semi_node.js <flowtab pkg dir> <table.mzfeat> <standards.csv> <params JSON text>
const fs = require("fs");
const path = require("path");
const tab = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const read = f => new Uint8Array(fs.readFileSync(f));
process.stdout.write(tab.flow_semi(read(process.argv[3]), read(process.argv[4]), process.argv[5]));
