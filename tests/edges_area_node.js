// The `edges` measure of the engine .wasm (peak_area, mode 3) for tests/test_edges_area_parity.py: the window, and each end alone (a == b), which is how the page asks for an end mean.
// usage: node edges_area_node.js <mzlab-wasm pkg dir> <trace json {rt, y}> <a> <b>
const fs = require("fs");
const path = require("path");
const w = require(path.join(process.argv[2], "mzlab_wasm.js"));
const t = JSON.parse(fs.readFileSync(process.argv[3], "utf8"));
const [a, b] = [+process.argv[4], +process.argv[5]];
const rt = new Float64Array(t.rt), y = new Float64Array(t.y), none = new Float64Array(0);
const end = v => JSON.parse(w.peak_area(rt, y, v, v, 3, none)).line[1];
process.stdout.write(JSON.stringify({ wasm: w.peak_area(rt, y, a, b, 3, none), ends: [end(a), end(b)] }));
