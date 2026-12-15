// Prints the JSON the browser makes for export.fbmn_bundle: `flow_fbmn` of the flowtab .wasm (what flow-web-fbmn.js does; wasm-bindgen --target nodejs); see tests/test_flowtab_fbmn_wasm.py.
// usage: node flowtab_fbmn_node.js <flowtab pkg dir> <table.mzfeat> <spectra.mgf> <ionnet.json>
const fs = require("fs");
const path = require("path");
const tab = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const read = f => new Uint8Array(fs.readFileSync(f));
process.stdout.write(tab.flow_fbmn(read(process.argv[3]), read(process.argv[4]), read(process.argv[5])));
