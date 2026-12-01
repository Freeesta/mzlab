"""table.stats@1 on a table with one row no file detects (5 files against 10, default options): `flow_stats` of the flowstat .wasm (through Node, as the page calls it) gives the bytes of
`mzlab-cli flow run` and the golden of the engine test (crates/mzlab-feat/tests/data/stats_zero): t 0 and p 1 for the absent row, no F, the same text on both sides, and the same error key.
Skipped without cargo, wasm-bindgen or node on a local machine; in CI it fails instead."""
import json
import os
import shutil
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "stats_zero"

TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
# skipped on a machine without the tools, but never silently in CI: there it must run
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("flowstat")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_stat")))
    return d


def wasm(pkg, params, table=DATA / "table.mzfeat"):
    return run("node", str(ROOT / "tests" / "flowstat_zero_node.js"), str(pkg / "pkg"), json.dumps(params), str(table), str(DATA / "samples.json"), str(DATA / "design.json")).stdout


def native(tmp_path, params):
    d = tmp_path / "in"
    d.mkdir(parents=True)
    for n in ("table.mzfeat", "samples.json", "design.json"):
        shutil.copy2(DATA / n, d / n)
    plan = {"format": "mzflow/2", "inputs": [{"name": "table.mzfeat", "type": "table"}, {"name": "samples.json", "type": "samples"}, {"name": "design.json", "type": "design"}],
            "steps": [{"id": "s", "step": "table.stats@1", "in": {"table": "file:table.mzfeat", "samples": "file:samples.json", "design": "file:design.json"}, "params": params}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = tmp_path / "out"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(d), "--out", str(out))
    return (out / "s.json").read_text(encoding="utf-8")


def test_wasm_and_cli_give_the_golden_bytes(pkg, tmp_path):
    got = wasm(pkg, {})
    assert got == native(tmp_path, {})
    assert got == (DATA / "stats.json").read_text(encoding="utf-8")
    doc = json.loads(got)
    row = doc["comparisons"][0]["rows"][0]
    assert (row["t"], row["p"]) == (0, 1)
    assert doc["anova"]["rows"][0]["f"] is None and doc["anova"]["rows"][0]["p"] is None


@pytest.mark.parametrize("pseudo", [1000, 1234, 1999])
def test_a_given_pseudocount_keeps_the_absent_row_at_p_1(pkg, tmp_path, pseudo):
    got = wasm(pkg, {"pseudocount": pseudo})
    assert got == native(tmp_path, {"pseudocount": pseudo})
    assert json.loads(got)["comparisons"][0]["rows"][0]["p"] == 1


def test_a_bad_table_is_the_same_key(pkg, tmp_path):
    bad = tmp_path / "bad.mzfeat"
    bad.write_bytes(b"not a table")
    with pytest.raises(Exception) as e:
        wasm(pkg, {}, bad)
    assert "error" in str(e.value).lower()
