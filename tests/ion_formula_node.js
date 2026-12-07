// Prints the answer of `ion_pattern` (arg "pattern") or `formula_mz` (arg "mz") of the engine .wasm (wasm-bindgen --target nodejs); an error goes to stderr as thrown, exit 1.
// usage: node ion_formula_node.js <pkg dir> pattern|mz <formula> <adduct> [<total m/z of the pattern>] (see tests/test_ion_formula_parity.py)
const path = require("path");
const [pkg, what, formula, adduct, mass] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_wasm.js"));
try {
  process.stdout.write(what === "pattern" ? w.ion_pattern(formula, adduct, mass || "") : w.formula_mz(formula, adduct));
} catch (e) {
  process.stderr.write(String(e));
  process.exit(1);
}
