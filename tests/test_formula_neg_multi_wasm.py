"""formula.ms1 of a doubly charged anion in the browser: `flow_ms1_rows` and `flow_ms1_join` of the `formula` .wasm (crates/mzlab-feat-wasm, feature flow_formula; through Node, as flow-web-ident.js
calls them) give the bytes of `mzlab-cli flow run` on a synthetic negative file whose one feature has charge 2, and the true formula is among the candidates with the ion `[M]-` named.
Skipped on a machine without cargo, wasm-bindgen, node or numpy; in CI (GITHUB_ACTIONS) those are required and a missing one fails."""
import json
import os
import shutil
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
# skipped on a machine without the tools, but never silently in CI: there it must run
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")

MZ = 205.07176   # [C16H26O12]2-: the atoms plus two electrons, per charge
PARAMS = {"ion": "[M-H]-", "z": 2, "tol_ppm": 5, "elements": "C:0-30,H:0-60,O:0-20", "nitrogen": "none", "rdb_min": 0, "max_results": 100, "max_charge": 3, "require_c13": True}
PLAN = {"format": "mzflow/2", "inputs": [{"name": "an.mzML", "type": "raw"}], "steps": [
    {"id": "t", "step": "features.table@1", "in": {"source": ["file:an.mzML"]}, "params": {"polarity": -1}},
    {"id": "f1", "step": "formula.ms1@1", "in": {"features": "t.report", "index": ["file:an.mzML"]}, "params": PARAMS}]}


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def made(tmp_path_factory):
    try:
        import numpy as np
    except ImportError:
        if CI:
            raise
        pytest.skip("numpy not available")
    import dati_sintetici as ds
    d = tmp_path_factory.mktemp("negmulti")
    ds.hr_series(d / "an.mzML", np.random.default_rng(3), [(MZ, 3.0, 0.07, 3e6), (MZ + 0.50167, 3.0, 0.07, 5.3e5), (MZ + 1.00335, 3.0, 0.07, 1e5)], rt_end=6.0, neg=True)
    (d / "plan.json").write_text(json.dumps(PLAN), encoding="utf-8")
    cli("flow", "run", str(d / "plan.json"), "--in", str(d), "--out", str(d / "out"))
    pkg = d / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(pkg), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_formula")))
    return d, pkg


def test_the_wasm_gives_the_bytes_of_the_cli_and_the_true_formula_is_found(made):
    d, pkg = made
    native = (d / "out" / "f1.json").read_text(encoding="utf-8")
    web = run("node", str(ROOT / "tests" / "formula_ms1_wasm_node.js"), str(pkg), json.dumps(PARAMS), str(d / "out" / "t.csv"), str(d / "an.mzML")).stdout
    assert web == native
    result = json.loads(native)["features"][0]["result"]
    assert result["ion_searched"] == "[M]-" and result["charge"]["value"] == 2
    hit = next(c for c in result["candidates"] if c["formula"] == "C16H26O12")
    assert abs(hit["error_ppm"]) < 1.0, hit
