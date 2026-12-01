// The `edges` measure of the engine .wasm (peak_area, mode 3) and the end means of picchi.js, for tests/test_edges_area_parity.py.
// usage: node edges_area_node.js <mzlab-wasm pkg dir> <picchi.js> <trace json {rt, y}> <a> <b>
const fs = require("fs");
const path = require("path");
const w = require(path.join(process.argv[2], "mzlab_wasm.js"));
const t = JSON.parse(fs.readFileSync(process.argv[4], "utf8"));
const [a, b] = [+process.argv[5], +process.argv[6]];
const src = fs.readFileSync(process.argv[3], "utf8");
const edge3 = eval("(" + /const edge3 = (.*?);\n/.exec(src)[1] + ")");
const near = v => t.rt.reduce((m, x, i) => (Math.abs(x - v) < Math.abs(t.rt[m] - v) ? i : m), 0);
process.stdout.write(JSON.stringify({ wasm: w.peak_area(new Float64Array(t.rt), new Float64Array(t.y), a, b, 3, new Float64Array(0)), js: [edge3(t.y, near(a)), edge3(t.y, near(b))] }));
