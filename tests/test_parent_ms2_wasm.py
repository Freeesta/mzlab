"""The engine .wasm (crates/mzlab-wasm, `parent_ms2`, what the Flow parent card asks the engine worker) gives the `parentms2/1` of a synthetic MS2 file
byte for byte like `mzlab-cli mol parent-ms2` (the app: crates/mzlab-desktop/tests/parent_ms2.rs), with and without the card's SHA-256, and a scan the file
does not hold as the keyed error `err.parent.scan`. Skipped without cargo, wasm-bindgen or node on a local machine only; in CI the wasm leg fails instead."""
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
from cargo_util import build, cli, run, wasm_leg

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import dati_sintetici as ds

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    d = tmp_path_factory.mktemp("parentms2")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    build("-p", "mzlab-cli")
    ds.ms2(d / "ref_ms2.mzML", np.random.default_rng(3))
    return d


def node(work, scan, sha=None):
    a = ["node", str(ROOT / "tests" / "parent_ms2_wasm_node.js"), str(work / "pkg"), str(work / "ref_ms2.mzML"), "ref_ms2.mzML", str(scan)]
    return subprocess.run(a + ([sha] if sha else []), cwd=ROOT, capture_output=True, encoding="utf-8")


@pytest.mark.parametrize("scan,card", [(40, False), (41, True), (1, False)])
def test_wasm_parent_ms2_equals_the_cli(work, tmp_path, scan, card):
    args = ["mol", "parent-ms2", str(work / "ref_ms2.mzML"), "--scan", str(scan), "--json"]
    sha = None
    if card:
        sha = json.loads(cli(*args).stdout)["sha256"]
        c = tmp_path / "card.json"
        c.write_text(json.dumps({"schema": "parent/1", "ms2": {"file": "ref_ms2.mzML", "sha256": sha, "scan": scan}}), encoding="utf-8")
        args = ["mol", "parent-ms2", str(work / "ref_ms2.mzML"), "--card", str(c), "--json"]
    site = node(work, scan, sha)
    assert site.returncode == 0, site.stderr
    assert site.stdout == cli(*args).stdout
    doc = json.loads(site.stdout)
    assert doc["scan"] == scan and doc["spectrum"]["ms_level"] == 2 and doc["same_file"] is (True if card else None)


def test_a_missing_scan_is_a_keyed_error(work):
    r = node(work, 99999)
    assert r.returncode == 1 and json.loads(r.stderr)["error_key"] == "err.parent.scan", r.stderr
