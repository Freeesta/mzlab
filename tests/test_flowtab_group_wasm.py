"""features.group@1 in the browser: `flow_group` of the flowtab .wasm on the synthetic table committed under crates/mzlab-feat/tests/data/group (doubly charged envelopes, a singly charged one,
Cl and Br steps, a lone +1.0034 pair) gives the bytes of `mzlab-cli flow run` and the golden text of the engine test (crates/mzlab-feat/tests/ionnet_charge.rs), for the defaults and `max_charge` 3.
Skipped without cargo, wasm-bindgen or node on a local machine; in CI it fails."""
import json
import shutil
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "group"

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
CASES = [({}, "z2.json"), ({"max_charge": 3}, "z2_max3.json")]


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("flowtab")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_tab")))
    return d


def wasm(pkg, params):
    return run("node", str(ROOT / "tests" / "flowtab_group_node.js"), str(pkg / "pkg"), json.dumps(params), str(DATA / "z2.mzfeat")).stdout


def native(tmp_path, params):
    d = tmp_path / "in"
    d.mkdir(parents=True)
    shutil.copy2(DATA / "z2.mzfeat", d / "z2.mzfeat")
    plan = {"format": "mzflow/2", "inputs": [{"name": "z2.mzfeat", "type": "table"}],
            "steps": [{"id": "grp", "step": "features.group@1", "in": {"table": "file:z2.mzfeat"}, "params": params}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = tmp_path / "out"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(d), "--out", str(out))
    return (out / "grp.json").read_text(encoding="utf-8")


@pytest.mark.parametrize("params,golden", CASES)
def test_wasm_cli_and_the_golden_give_the_same_bytes(pkg, tmp_path, params, golden):
    text = wasm(pkg, params)
    assert text == native(tmp_path, params)
    assert text == (DATA / golden).read_text(encoding="utf-8")


def test_the_doubly_charged_envelopes_are_read_at_two(pkg):
    v = json.loads(wasm(pkg, {}))
    assert v["charge"][:24] == [2] * 24 and v["iso"][:6] == [0, 1, 2, 0, 1, 2]
