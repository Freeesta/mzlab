"""export.inclusion with a table and its samples in the browser: `flow_inclusion` of the interp .wasm (through Node, as flow-web-inclusion.js does) gives the bytes of
`mzlab-cli flow run` (and of the engine's committed list) on the synthetic table with two blanks committed under crates/mzlab-feat/tests/data/inclusion, for the defaults and
two sets of parameters. Skipped without cargo, wasm-bindgen or node; in CI it must run."""
import json
import os
import shutil
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "inclusion"

TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")
DEFAULTS = {"adducts": "[M+H]+", "rt_window": 0.5, "blank_fold": 3, "blank_tol": 0}


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("interp")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "interp")))
    return d


def wasm(pkg, params):
    files = [str(DATA / n) for n in ("products.json", "table.mzfeat", "samples.json")]
    return run("node", str(ROOT / "tests" / "inclusion_blank_node.js"), str(pkg), json.dumps({**DEFAULTS, **params}), *files).stdout


def native(tmp_path, params):
    for n in ("products.json", "table.mzfeat", "samples.json"):
        shutil.copy2(DATA / n, tmp_path / n)
    plan = {"format": "mzflow/2", "inputs": [{"name": "products.json", "type": "tp"}, {"name": "table.mzfeat", "type": "table"}, {"name": "samples.json", "type": "samples"}],
            "steps": [{"id": "inc", "step": "export.inclusion@1", "in": {"tp": "file:products.json", "table": "file:table.mzfeat", "samples": "file:samples.json"},
                       "params": {"adducts": "[M+H]+", **params}}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(tmp_path), "--out", str(tmp_path / "out"))
    return (tmp_path / "out" / "inc.csv").read_text(encoding="utf-8")


@pytest.mark.parametrize("params", [{}, {"blank_fold": 2}, {"blank_tol": -0.01}])
def test_wasm_and_cli_give_the_same_bytes(pkg, tmp_path, params):
    assert wasm(pkg, params) == native(tmp_path, params)


def test_the_defaults_are_the_committed_list(pkg):
    assert wasm(pkg, {}) == (DATA / "list.csv").read_text(encoding="utf-8")
