"""NORM-UNSCALED-CELLS: a file with no normalisation factor (a blank without the internal standard) is written as an empty cell, never as area 0, and the counts name it. The
three-file table is committed (crates/mzlab-feat/tests/data/unscaled); the app (native example `table`), the .wasm (through Node) and `mzlab-cli flow run` (table.filter) give the same
bytes. In CI the tools are required: a missing one fails the test instead of skipping it."""
import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest
from cargo_util import build, cli, run as crun

ROOT = Path(__file__).resolve().parents[1]
TABLE = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "unscaled" / "unscaled.mzfeat"
TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")
KINDS = ["sample", "sample", "blank"]
# the standard is the first row (id 1); the blank has no peak of it, so its factor is NaN
SPEC = {"normalize": {"method": "istd", "istd": {"id": 1}}, "filter": [{"rule": "blank", "value": 0.05}]}


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


def sh(*a):
    return subprocess.run(a, cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def samples_doc():
    rows = [{"blank_kind": None, "compound": "", "concentration": None, "concentration_unit": None, "file": f"f{i}.mzML", "injection_order": i + 1, "istd": False, "kind": k,
             "note": "", "replicate": 1, "series": "", "sha256": "00" * 32, "time": None, "time_confirmed": False, "time_min": None, "time_unit": "min"} for i, k in enumerate(KINDS)]
    return {"schema": "samples/1", "samples": rows}


@pytest.fixture(scope="module")
def outs(tmp_path_factory):
    root = tmp_path_factory.mktemp("unscaled")
    build("-p", "mzlab-feat-table-wasm", "--example", "table", runner=sh)
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-table-wasm", runner=sh)
    pkg = root / "pkg"
    sh("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(pkg), "target/wasm32-unknown-unknown/release/mzlab_feat_table_wasm.wasm")
    (root / "samples.json").write_text(json.dumps(samples_doc()))
    (root / "spec.json").write_text(json.dumps(SPEC))
    args = [str(TABLE), str(root / "samples.json"), str(root / "spec.json"), "1"]
    res = {}
    for name, cmd in (("nat", ["target/release/examples/table"]), ("wasm", ["node", str(ROOT / "tests/feat_table_node.js"), str(pkg)])):
        d = root / name
        d.mkdir()
        subprocess.run([*cmd, str(d), *args], cwd=ROOT, check=True, capture_output=True, encoding="utf-8", env={**os.environ, "MZLAB_TABLES_ONLY": "1"})
        res[name] = d
    return root, res


def test_wasm_and_app_write_the_same_files(outs):
    _, res = outs
    for f in ("view.json", "full.csv", "quant.csv", "features.csv", "features.rows.json", "full_mzmine.csv"):
        assert (res["nat"] / f).read_bytes() == (res["wasm"] / f).read_bytes(), f


def test_the_unscaled_cell_is_empty_and_named(outs):
    _, res = outs
    nat = res["nat"]
    full = (nat / "full.csv").read_text().splitlines()
    assert full[2].endswith(",,100000,DETECTED"), full[2]  # no area, the measured height and state stay
    quant = (nat / "quant.csv").read_text().splitlines()
    assert quant[2].endswith(",90000,45000,") and quant[1].endswith(",0"), quant  # a file with no peak is 0, a file with no factor is empty
    assert (nat / "features.csv").read_text().splitlines()[2].endswith(";DETECTED;;DETECTED")
    counts = json.loads((nat / "view.json").read_text())["counts"]
    assert counts["unscaled"] == {"total": 1, "files": ["f2.mzML"]}


def test_the_cli_plan_logs_the_same_unscaled_file(outs):
    root, res = outs
    d = root / "plan"
    d.mkdir()
    shutil.copy2(TABLE, d / "table.mzfeat")
    shutil.copy2(root / "samples.json", d / "samples.json")
    params = {"normalize": "istd", "istd_id": 1, "blank_ratio": 0.05}
    plan = {"format": "mzflow/2", "inputs": [{"name": "table.mzfeat", "type": "table"}, {"name": "samples.json", "type": "samples"}],
            "steps": [{"id": "f", "step": "table.filter@2", "in": {"table": "file:table.mzfeat", "samples": "file:samples.json"}, "params": params}]}
    (d / "plan.json").write_text(json.dumps(plan))
    cli("flow", "run", str(d / "plan.json"), "--in", str(d), "--out", str(d / "out"), runner=crun)
    view = json.loads((d / "out" / "f.json").read_text())
    assert view["counts"]["unscaled"] == {"total": 1, "files": ["f2.mzML"]}
