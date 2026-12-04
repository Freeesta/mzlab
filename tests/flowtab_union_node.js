// Prints the target list and the union/1 text the browser makes for features.union: flow_table_polarity and flow_series_csv of the flowtab .wasm for each table, union_tables of the rotte .wasm, flow_union_log
// (what flow-web-union.js does; wasm-bindgen --target nodejs); see tests/test_flowtab_union_wasm.py.
// usage: node flowtab_union_node.js <flowtab pkg dir> <rotte pkg dir> <params json> <table.mzfeat>...
const fs = require("fs");
const path = require("path");
const tab = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const rotte = require(path.join(process.argv[3], "mzlab_rotte_wasm.js"));
const files = process.argv.slice(5);
// as the page does: the polarity of each table, its CSV with all of them and its place, the join, then the polarity choices in the document
const bytes = files.map(f => new Uint8Array(fs.readFileSync(f))), aligned = !!JSON.parse(process.argv[4]).states;
const pols = JSON.stringify(bytes.map(b => tab.flow_table_polarity(b)));
const tables = files.map((f, k) => ({ name: path.basename(f), text: tab.flow_series_csv(bytes[k], aligned, pols, k) }));
const doc = tab.flow_union_log(rotte.union_tables(JSON.stringify({ tables, params: JSON.parse(process.argv[4]) })), JSON.stringify(files.map(f => path.basename(f))), pols);
process.stdout.write(JSON.stringify({ csv: JSON.parse(doc).csv, doc }));
