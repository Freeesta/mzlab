"""`tablediff/1` in the browser: the export `table_diff` of the table .wasm (through Node, reading the tables by offset as the worker does) gives the bytes
of `mzlab-cli table diff` and of the engine golden (crates/mzlab-feat/tests/data/tablediff, written by `mzlab-feat/tests/tablediff.rs`); the app route
`feat/table (kind=diff)` is the third leg (`crates/mzlab-desktop/src/feat_tablediff_tests.rs`). Skipped without cargo, wasm-bindgen or node on a local machine; in
CI it fails instead."""
import json
import subprocess
from pathlib import Path

import pytest
from cargo_util import cli, cli_argv, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "tablediff"
A, B, SAMPLES = DATA / "a.mzfeat", DATA / "b.mzfeat", DATA / "samples.json"

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("table") / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-table-wasm")))
    return d


def wasm(pkg, params, samples=SAMPLES, fmt="json", b=B):
    return run("node", str(ROOT / "tests" / "tablediff_node.js"), str(pkg), json.dumps(params) if params else "", str(samples or ""), fmt, str(A), str(b)).stdout


# each case: the JSON the page sends and the same parameters as --set of the CLI
CASES = [({}, []), ({"rt_tol": 0.3, "list_kept": 1}, ["rt_tol=0.3", "list_kept=1"]), ({"ppm": 1, "da": 0.0005}, ["ppm=1", "da=0.0005"])]


@pytest.mark.parametrize("params,sets", CASES)
def test_wasm_and_cli_give_the_same_bytes(pkg, params, sets):
    got = wasm(pkg, params)
    argv = [x for s in sets for x in ("--set", s)]
    assert got + "\n" == cli("table", "diff", str(A), str(B), "--samples", str(SAMPLES), "--json", *argv).stdout
    if not params:
        assert got == DATA.joinpath("tablediff.json").read_text(encoding="utf-8")


def test_the_csv_is_the_golden_and_the_cli_csv(pkg):
    got = wasm(pkg, {"list_kept": 1}, fmt="csv")
    assert got == DATA.joinpath("tablediff.csv").read_text(encoding="utf-8")
    assert got == cli("table", "diff", str(A), str(B), "--samples", str(SAMPLES), "--format", "csv", "--set", "list_kept=1").stdout


def test_tables_of_other_files_are_the_same_key(pkg):
    other = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "polpair" / "pos.mzfeat"
    with pytest.raises(subprocess.CalledProcessError) as e:
        wasm(pkg, {}, None, b=other)
    assert "err.tablediff.files" in str(e.value.stderr)
    r = subprocess.run(cli_argv("table", "diff", str(A), str(other), "--json"), capture_output=True, encoding="utf-8")
    assert r.returncode == 1 and json.loads(r.stdout)["error_key"] == "err.tablediff.files"
