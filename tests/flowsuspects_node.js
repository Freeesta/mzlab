// Prints the .mzfeat bytes the browser makes for tp.suspects: flow_suspects of the interp .wasm over a hypotheses/3 file (what flow-web-tp.js does; wasm-bindgen --target nodejs);
// see tests/test_flowsuspects_wasm.py. usage: node flowsuspects_node.js <interp pkg dir> <params json> <hypotheses.json> <out.mzfeat>
const fs = require("fs");
const path = require("path");
const w = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
fs.writeFileSync(process.argv[5], Buffer.from(w.flow_suspects(process.argv[3], new Uint8Array(fs.readFileSync(process.argv[4])))));
