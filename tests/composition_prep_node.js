// Prints the JSON that the engine .wasm (wasm-bindgen --target nodejs) gives for each query of a JSON list: `composition`, the export the page calls for api/composition.
// usage: node composition_prep_node.js <pkg dir> <queries.json> (see tests/test_composition_prep_wasm.py)
const fs = require("fs");
const path = require("path");
const [pkg, file] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_wasm.js"));
process.stdout.write(JSON.stringify(JSON.parse(fs.readFileSync(file, "utf8")).map(q => w.composition(q))));
