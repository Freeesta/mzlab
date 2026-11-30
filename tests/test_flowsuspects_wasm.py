"""tp.suspects@1 in the browser: `flow_suspects` of the interp .wasm (through Node, as flow-web-tp.js calls it) gives the bytes of `mzlab-cli flow run` (the step has no command of its own:
`flow run` is its CLI route) on the registry that tp.generate wrote for a synthetic parent formula, for the defaults and two sets of parameters, and the same error key.
Skipped without cargo, wasm-bindgen or node on a local machine; in CI it fails instead."""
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
DEFAULTS = {"rt": 0, "rt_win": 1, "rt_end": 60}


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("interp")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"),
        str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "interp")))
    return d


def native(tmp_path, params):
    """The registry and the table of a `flow run` of tp.generate -> tp.suspects on a synthetic parent."""
    tmp_path.mkdir(parents=True, exist_ok=True)
    (tmp_path / "parent.txt").write_text("C13H24N4O3S\n", encoding="utf-8")
    plan = {"format": "mzflow/2", "inputs": [{"name": "parent.txt", "type": "structure"}],
            "steps": [{"id": "gen", "step": "tp.generate@1", "in": {"parent": "file:parent.txt"}},
                      {"id": "sus", "step": "tp.suspects@1", "in": {"hypotheses": "gen.hypotheses"}, "params": params}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = tmp_path / "out"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(tmp_path), "--out", str(out))
    return out / "gen.json", (out / "sus.mzfeat").read_bytes()


def wasm(pkg, params, registry, tmp_path):
    out = tmp_path / "wasm.mzfeat"
    run("node", str(ROOT / "tests" / "flowsuspects_node.js"), str(pkg / "pkg"), json.dumps({**DEFAULTS, **params}), str(registry), str(out))
    return out.read_bytes()


@pytest.mark.parametrize("params", [{}, {"rt": 4.5, "rt_win": 0.5}, {"rt_end": 30}])
def test_wasm_and_cli_give_the_same_bytes(pkg, tmp_path, params):
    registry, table = native(tmp_path / "n", params)
    assert len(table) > 100
    (tmp_path / "w").mkdir()
    assert wasm(pkg, params, registry, tmp_path / "w") == table


def test_a_bad_value_is_the_same_key(pkg, tmp_path):
    registry, _ = native(tmp_path / "n", {})
    (tmp_path / "w").mkdir()
    with pytest.raises(Exception) as e:
        wasm(pkg, {"rt": -1}, registry, tmp_path / "w")
    assert "err.suspects.param" in str(e.value)
