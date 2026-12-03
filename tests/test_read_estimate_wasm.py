"""The read estimate of the `.wasm` (crates/mzlab-feat-wasm, nodejs target) on the fixture tests/dati/read_estimate.json: `flow_ms2` refuses `spectra.ms2`
with `error.memoryBudget` (phase `read`) and the expected estimate where the fixture says `refused` and writes the MGF where it says `memory`, as the Rust
route and `flow run` do (their tests read the same fixture). The example `read_estimate --fixture` writes the mzML. Skipped without cargo, the wasm32
target, wasm-bindgen or node."""
import json
import subprocess
from pathlib import Path

from cargo_util import example, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()

NODE = r"""
const fs = require("fs");
const [pkg, file, cases] = process.argv.slice(1);
const m = require(pkg + "/mzlab_feat_wasm.js");
const bytes = fs.readFileSync(file);
const read = (k, at, n) => new Uint8Array(bytes.subarray(at, at + n));   // the page reads the file by blocks
const out = [];
for (const c of JSON.parse(cases)) {
  let n = 0, err = null;
  try { n = m.flow_ms2("{}", "estimate.mzML", read, bytes.length, undefined, c.budget_mb).length; } catch (e) { err = JSON.parse(String(e && e.message || e)); }
  out.push({ n, err });
}
console.log(JSON.stringify(out));
"""


# An over-budget file is refused before it is read: the .wasm holds no copy of it, so its linear memory stays under the size of the file.
BIG = r"""
const fs = require("fs");
const [pkg, file, mb] = process.argv.slice(1);
const m = require(pkg + "/mzlab_feat_wasm.js");
const bytes = fs.readFileSync(file);
let asked = 0, err = null;
const read = (k, at, n) => { asked += n; return new Uint8Array(bytes.subarray(at, at + n)); };
try { m.flow_ms2("{}", "big.mzML", read, bytes.length, undefined, Number(mb)); } catch (e) { err = JSON.parse(String(e && e.message || e)); }
console.log(JSON.stringify({ size: bytes.length, memory: m.memory_bytes(), asked, err }));
"""


def run(*a):
    return subprocess.run(a, cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def test_the_wasm_read_refusal_follows_the_fixture(tmp_path):
    spec = json.loads((ROOT / "tests/dati/read_estimate.json").read_text(encoding="utf-8"))
    mzml = tmp_path / "estimate.mzML"
    example("mzlab-feat-wasm", "read_estimate", "--fixture", str(mzml), runner=run)
    pkg = tmp_path / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(pkg), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", runner=run)))
    got = json.loads(run("node", "-e", NODE, str(pkg), str(mzml), json.dumps(spec["cases"])))
    for case, g in zip(spec["cases"], got, strict=True):
        if case["via"] == "memory":
            assert g["err"] is None and g["n"] > 0, (case, g)
        else:
            assert g["err"]["error_key"] == "error.memoryBudget" and g["n"] == 0, (case, g)
            p = g["err"]["params"]
            assert (p["fase"], int(p["stima_mb"]), int(p["budget_mb"])) == ("read", spec["mb"], case["budget_mb"]), p


def test_a_refused_file_is_never_held_in_the_wasm_memory(tmp_path):
    big = tmp_path / "big.mzML"
    run("python3", "tools/mzml_grande.py", str(big), "40", "130000")   # about 65 MB of invented profile scans
    pkg = tmp_path / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(pkg), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", runner=run)))
    got = json.loads(run("node", "-e", BIG, str(pkg), str(big), "32"))
    assert got["err"]["error_key"] == "error.memoryBudget" and got["err"]["params"]["fase"] == "read", got
    assert got["memory"] < got["size"], got
    assert got["asked"] <= got["size"], got   # the estimate reads the tags once, in blocks, and no more
