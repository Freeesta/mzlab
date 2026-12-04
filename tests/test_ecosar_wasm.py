"""ECOSAR by file exchange in the browser: `ecosar` of the molkit .wasm (through Node) gives the bytes of `mzlab-cli mol ecosar --json` and of tests/dati/ecosar.json (which the app
route `feat/grafo` kind `ecosar` reads too, crates/mzlab-desktop/tests/ecosar.rs): the input list, the `ecosar/1` predictions and the joined table; a bad result file is a keyed error.
Skipped on a machine without cargo, wasm-bindgen or node, never in CI."""
import json
import subprocess
from pathlib import Path

import pytest
from cargo_util import build, cli, wasm_leg

ROOT = Path(__file__).resolve().parents[1]
FX = json.loads((ROOT / "tests" / "dati" / "ecosar.json").read_text(encoding="utf-8"))
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


def run(*a):
    return subprocess.run(a, cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def text(rel):
    return (ROOT / rel).read_text(encoding="utf-8")


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    out = tmp_path_factory.mktemp("molkit")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-mol-wasm", runner=run)
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(out), "target/wasm32-unknown-unknown/release/mzlab_mol_wasm.wasm")
    return out


def site(pkg, tmp_path, request):
    f = tmp_path / "req.json"
    f.write_text(json.dumps(request), encoding="utf-8")
    return run("node", "tests/molkit_wasm_node.js", str(pkg), f"@{f}", "ecosar").rstrip("\n")


def test_the_input_list_through_wasm_equals_the_cli_and_the_fixture(pkg, tmp_path):
    got = site(pkg, tmp_path, {"structures": text(FX["export"]["file"])})
    assert got == FX["export"]["input"]
    assert cli("mol", "ecosar", str(ROOT / FX["export"]["file"]), "--json", runner=run).rstrip("\n") == got


def test_the_predictions_and_the_table_through_wasm_equal_the_cli_and_the_fixture(pkg, tmp_path):
    result, table = FX["read"]["file"], FX["table"]["file"]
    got = site(pkg, tmp_path, {"read": text(result)})
    assert got == FX["read"]["list"]
    assert cli("mol", "ecosar", "--read", str(ROOT / result), "--json", runner=run).rstrip("\n") == got
    joined = site(pkg, tmp_path, {"read": text(result), "table": text(table)})
    assert joined == FX["table"]["out"]
    assert cli("mol", "ecosar", "--read", str(ROOT / result), "--table", str(ROOT / table), "--json", runner=run).rstrip("\n") == joined


def test_a_bad_result_file_is_a_keyed_error(pkg, tmp_path):
    f = tmp_path / "bad.json"
    f.write_text(json.dumps({"read": "a,b\n1,2\n"}), encoding="utf-8")
    r = subprocess.run(["node", "tests/molkit_wasm_node.js", str(pkg), f"@{f}", "ecosar"], cwd=ROOT, capture_output=True, encoding="utf-8")
    assert r.returncode == 1 and json.loads(r.stderr)["error_key"] == "error.ecosar.columns", r.stderr
