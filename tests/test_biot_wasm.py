"""BioTransformer by file exchange in the browser: `tp_biot` and `tp_generate` of the mzlab-feat-wasm .wasm (through Node) give the bytes of `mzlab-cli mol biot` and of
`mzlab-cli flow run` (and of the app route, crates/mzlab-desktop/tests/biot.rs) for tests/dati/biotransformer.json: the input file of a parent, the `imported/1` list of an
output file, and the registry of `tp.generate` with the output on its `imported` input. Skipped on a machine without cargo, wasm-bindgen or node, never in CI."""
import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
FX = json.loads((ROOT / "tests" / "dati" / "biotransformer.json").read_text(encoding="utf-8"))
RULES = ROOT / "TP_Mine" / "data" / "regole_tp_3.json"

TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS") or os.environ.get("CI"))
# skipped on a machine without the tools, but never silently in CI: there it must run
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("hr")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", runner=run)))
    return d / "pkg"


def biot(pkg, request):
    return run("node", str(ROOT / "tests" / "biot_wasm_node.js"), str(pkg), json.dumps(request)).stdout


def test_the_input_file_through_wasm_equals_the_cli_and_the_fixture(pkg):
    want = FX["export"]["input"]
    for req in FX["export"]["requests"]:
        assert biot(pkg, req) == want
    assert cli("mol", "biot", *FX["export"]["cli"], runner=lambda *a: run(*a).stdout) == want


def test_the_list_through_wasm_equals_the_cli_and_the_fixture(pkg):
    csv = (ROOT / FX["read"]["file"]).read_text(encoding="utf-8")
    got = biot(pkg, {"read": csv})
    assert got == FX["read"]["list"]
    assert cli("mol", "biot", str(ROOT / FX["read"]["file"]), runner=lambda *a: run(*a).stdout) == got + "\n"


def test_a_bad_output_file_is_a_keyed_error(pkg):
    r = subprocess.run(["node", str(ROOT / "tests" / "biot_wasm_node.js"), str(pkg), json.dumps({"read": "a,b\n1,2\n"})], cwd=ROOT, capture_output=True, encoding="utf-8")
    assert r.returncode == 1 and json.loads(r.stderr)["error_key"] == "error.biot.columns", r.stderr


def test_the_registry_with_the_list_equals_the_cli_and_the_fixture(pkg, tmp_path):
    reg, listing = FX["registry"], ROOT / FX["registry"]["imported"]
    site = run("node", str(ROOT / "tests" / "tp_generate_node.js"), str(pkg), str(RULES), reg["parent"], "{}", str(listing)).stdout
    (tmp_path / "parent.txt").write_text(reg["parent"] + "\n", encoding="utf-8")
    shutil.copy(listing, tmp_path / "out.csv")
    plan = {"format": "mzflow/2", "inputs": [{"name": "parent.txt", "type": "structure"}, {"name": "out.csv", "type": "structure"}],
            "steps": [{"id": "g", "step": "tp.generate@1", "in": {"parent": "file:parent.txt", "imported": ["file:out.csv"]}, "params": {}}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(tmp_path), "--out", str(tmp_path / "out"))
    native = (tmp_path / "out" / "g.json").read_text(encoding="utf-8")
    assert site == native
    assert len(site.encode()) == reg["bytes"] and hashlib.sha256(site.encode()).hexdigest() == reg["sha256"]
