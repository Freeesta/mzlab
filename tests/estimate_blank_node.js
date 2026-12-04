// Runs `estimate_blank` of the hr .wasm (wasm-bindgen --target nodejs) on each body of a JSON array file and prints {s: text} or {e: error key} per body; see tests/test_estimate_blank_wasm.py.
// usage: node estimate_blank_node.js <pkg dir> <bodies.json>
const fs = require("fs");
const path = require("path");
const m = require(path.join(process.argv[2], "mzlab_feat_wasm.js"));
const bodies = JSON.parse(fs.readFileSync(process.argv[3], "utf8"));
const out = bodies.map(b => { try { return { s: m.estimate_blank(JSON.stringify(b)) }; } catch (e) { try { return { e: JSON.parse(e).error_key }; } catch { return { e: String(e) }; } } });
process.stdout.write(JSON.stringify(out));
