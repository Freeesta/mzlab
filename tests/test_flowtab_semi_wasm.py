"""quant.semi_estimate@1 in the browser: `flow_semi` of the flowtab .wasm on the synthetic table committed under crates/mzlab-feat/tests/data/group and an invented standards file gives the
estimates and the model of `mzlab-cli flow run`, byte for byte. Skipped without cargo, wasm-bindgen or node on a local machine; in CI it fails."""
import json
import shutil
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "group"

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()

STANDARDS = "id,conc\n1,10\n2,20\n3,30\n"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("flowtab")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_tab")))
    return d


def test_wasm_and_cli_write_the_same_files(pkg, tmp_path):
    d = tmp_path / "in"
    d.mkdir()
    shutil.copy2(DATA / "z2.mzfeat", d / "z2.mzfeat")
    (d / "s.csv").write_text(STANDARDS, encoding="utf-8")
    plan = {"format": "mzflow/2", "inputs": [{"name": "z2.mzfeat", "type": "table"}, {"name": "s.csv", "type": "report"}],
            "steps": [{"id": "sq", "step": "quant.semi_estimate@1", "in": {"table": "file:z2.mzfeat", "standards": "file:s.csv"}, "params": {"unit": "ug/L"}}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = tmp_path / "out"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(d), "--out", str(out))
    page = json.loads(run("node", str(ROOT / "tests" / "flowtab_semi_node.js"), str(pkg / "pkg"), str(d / "z2.mzfeat"), str(d / "s.csv"), '{"unit":"ug/L"}').stdout)
    read = lambda n: (out / n).read_text(encoding="utf-8")
    assert page["csv"] == read("sq.semi.csv")
    assert page["model"] == read("sq.semi.json")
    assert page["csv"].startswith("id,mz,rt_min,area,conc_estimate,")
    assert page["csv"].splitlines()[1].endswith(",ug/L")
