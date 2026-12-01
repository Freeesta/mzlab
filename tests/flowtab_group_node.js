// Prints the ionnet/1 text the browser makes for features.group: `flow_group` of the flowtab .wasm on one per-ion table (what flow-web-group.js does;
// wasm-bindgen --target nodejs); see tests/test_flowtab_group_wasm.py.
// usage: node flowtab_group_node.js <flowtab pkg dir> <params json> <table.mzfeat>
const fs = require("fs");
const path = require("path");
const tab = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const g = tab.flow_group(process.argv[3], new Uint8Array(fs.readFileSync(process.argv[4])), 0);
process.stdout.write(g.take_text());
