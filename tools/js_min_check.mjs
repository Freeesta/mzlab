// Proof for tools/js_min.py, reading "source<TAB>shrunk" pairs on stdin.
// Default (needs acorn, e.g. NODE_PATH=<dir with node_modules/acorn>): both parse to the same tree, positions left out.
// --syntax (Node alone, the CI's javascript job): every shrunk script compiles as the same kind (classic or module) as its source.
//   python3 tools/js_min.py --pairs mzlab/web /tmp/min | node --experimental-vm-modules tools/js_min_check.mjs --syntax
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const syntaxOnly = process.argv.includes("--syntax");
const require = createRequire(import.meta.url);
const acorn = syntaxOnly ? null : require("acorn");
const SKIP = new Set(["start", "end", "loc", "range"]);
const strip = (n) => Array.isArray(n) ? n.map(strip)
  : n && typeof n === "object" ? Object.fromEntries(Object.entries(n).filter(([k]) => !SKIP.has(k)).map(([k, v]) => [k, strip(v)])) : n;

function tree(text) {
  for (const sourceType of ["script", "module"]) {
    try { return JSON.stringify(strip(acorn.parse(text, { ecmaVersion: "latest", sourceType, allowHashBang: true }))); } catch (e) { if (sourceType === "module") throw e; }
  }
}
// "script" or "module": the first kind V8 compiles the text as (nothing runs)
function kind(text) {
  try { new vm.Script(text); return "script"; } catch { /* not a classic script */ }
  try { new vm.SourceTextModule(text); return "module"; } catch (e) { throw new Error("does not compile: " + e.message); }
}

let bad = 0, n = 0;
for (const line of readFileSync(0, "utf8").split("\n").filter(Boolean)) {
  const [a, b] = line.split("\t");
  n++;
  try {
    const [x, y] = [readFileSync(a, "utf8"), readFileSync(b, "utf8")];
    const same = syntaxOnly ? kind(x) === kind(y) : tree(x) === tree(y);
    if (!same) { bad++; console.error((syntaxOnly ? "different kind: " : "different tree: ") + a); }
  } catch (e) { bad++; console.error(a + ": " + e.message); }
}
console.log(`${n - bad}/${n} scripts ${syntaxOnly ? "compile as their source does" : "parse to the same tree"}`);
process.exit(bad ? 1 : 0);
