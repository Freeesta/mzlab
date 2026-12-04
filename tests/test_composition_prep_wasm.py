"""The spectrum preparation of the elemental composition (centroiding, S/N cut, observed M+1/M and M+2/M, minimum fit) gives the same bytes in the browser engine (`composition` of the
mzlab-wasm .wasm, through Node, the export of the page; the app calls the same `comproute::composition_route` through `lr_composition`) and in `mzlab-cli ion composition`, on the synthetic
profile spectrum of tests/golden/ref/composition_prep.json (an isotope pattern and noise; cent=max, sn>0; one case with an MS2 and a minimum fit). Skipped without cargo, wasm-bindgen or node
on a machine; in CI it fails."""
import json
from pathlib import Path
from urllib.parse import quote, unquote

import pytest
from cargo_util import build, cli, run, wasm_leg

ROOT = Path(__file__).resolve().parents[1]
GOLDEN = json.loads((ROOT / "tests" / "golden" / "ref" / "composition_prep.json").read_text(encoding="utf-8"))

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
SCORE = ("r200", "sppm", "sint", "isotol", "imin", "inoise", "fppm", "norm", "w")


def settings(case):
    """The settings the page sends beside the raw spectrum, as (name, value) pairs of the case's old query."""
    old = {k: unquote(v) for k, v in (p.split("=", 1) for p in case["old_query"].split("&"))}
    return {k: v for k, v in old.items() if k in SCORE or k in ("ion", "tol", "unit", "max", "n", "rdb", "elements", "rules")} | {k: str(v) for k, v in case["params"].items()}


def query(case):
    s = settings(case)
    q = f"mz={GOLDEN['mz']}&spec={quote(GOLDEN['spec'], safe='')}&" + "&".join(f"{k}={quote(v, safe='')}" for k, v in s.items())
    return q + (f"&ms2={quote(case['ms2'], safe='')}" if case["ms2"] else "")


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("comp")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    build("-p", "mzlab-cli")
    return d


def test_wasm_and_cli_give_the_same_bytes(pkg, tmp_path):
    cases = GOLDEN["cases"]
    (tmp_path / "q.json").write_text(json.dumps([query(c) for c in cases]), encoding="utf-8")
    wasm = json.loads(run("node", str(ROOT / "tests" / "composition_prep_node.js"), str(pkg / "pkg"), str(tmp_path / "q.json")).stdout)
    (tmp_path / "spec.txt").write_text(GOLDEN["spec"], encoding="utf-8")
    for c, got in zip(cases, wasm):
        args = ["ion", "composition", str(GOLDEN["mz"]), "--spectrum", str(tmp_path / "spec.txt")]
        if c["ms2"]:
            (tmp_path / "ms2.txt").write_text(c["ms2"], encoding="utf-8")
            args += ["--ms2", str(tmp_path / "ms2.txt")]
        for k, v in settings(c).items():
            args += ["--set", f"{k}={v}"]
        assert got and cli(*args).stdout == got + "\n", c["name"]
        assert '"prep":{' in got
