// Prints samples_model(request) of the rolewords .wasm (wasm-bindgen --target nodejs); see tests/test_rolewords_wasm.py. An error: its JSON on stderr, exit 1.
const path = require("path");
const w = require(path.join(process.argv[2], "mzlab_rolewords_wasm.js"));
try { process.stdout.write(w.samples_model(process.argv[3])); } catch (e) { process.stderr.write(String(e)); process.exit(1); }
