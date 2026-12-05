"""`polpair/1` in the browser: the export `cross_polarity` of the table .wasm (through Node, reading the tables by offset as the worker does) gives the bytes of
`mzlab-cli table polpair` and of the engine golden (crates/mzlab-feat/tests/data/polpair, written by `mzlab-feat/tests/polpair.rs`); the app route `feat/polpair`
is the third leg (`crates/mzlab-desktop/src/feat_polpair_tests.rs`). Skipped without cargo, wasm-bindgen or node on a local machine; in CI it fails instead."""
import json
import subprocess
from pathlib import Path

import pytest
from cargo_util import cli, cli_argv, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "polpair"
POS, NEG = DATA / "pos.mzfeat", DATA / "neg.mzfeat"

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("table") / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-table-wasm")))
    return d


def wasm(pkg, params, neg=NEG):
    return run("node", str(ROOT / "tests" / "polpair_node.js"), str(pkg), json.dumps(params), str(POS), str(neg)).stdout


# each case: the JSON the page sends and the same parameters as --set of the CLI
CASES = [({}, []), ({"trend": False, "rt_tol": 1.5}, ["trend=off", "rt_tol=1.5"]), ({"ppm": 0.5, "min_r": 0.95, "min_common": 5}, ["ppm=0.5", "min_r=0.95", "min_common=5"])]


@pytest.mark.parametrize("params,sets", CASES)
def test_wasm_and_cli_give_the_same_bytes(pkg, params, sets):
    got = wasm(pkg, params)
    argv = [x for s in sets for x in ("--set", s)]
    assert got + "\n" == cli("table", "polpair", str(POS), str(NEG), "--json", *argv).stdout
    if not params:
        assert got == DATA.joinpath("polpair.json").read_text(encoding="utf-8")


def test_tables_of_other_files_are_the_same_key(pkg, tmp_path):
    other = bytearray(NEG.read_bytes())
    at = other.find(b"s5.mzML")
    other[at:at + 7] = b"s9.mzML"
    p = tmp_path / "other.mzfeat"
    p.write_bytes(bytes(other))
    with pytest.raises(subprocess.CalledProcessError) as e:
        wasm(pkg, {}, p)
    assert "error.polpair.files" in str(e.value.stderr)
    r = subprocess.run(cli_argv("table", "polpair", str(POS), str(p), "--json"), capture_output=True, encoding="utf-8")
    assert r.returncode == 1 and json.loads(r.stdout)["error_key"] == "error.polpair.files"

