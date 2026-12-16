"""A .wiff with two kinds of sample (`mistopi` of tools/wiff_mixed_pi.py, synthetic: sample 1 Full Scan, sample 2 code 6, precursor ion) on the site: the engine
(mzlab-wasm, `build_mzidx_native`) has no .wiff reader, so both samples are indexed through the `sciex` module, the sample of code 6 as precursor-ion scans and not as level-1
scans (tests/test_wiff_programmati_sito.py, crates/mzlab-lettori/tests/sciex_probe.rs). Skipped without cargo, wasm-bindgen or node."""
import subprocess
import sys
from pathlib import Path

import pytest
from cargo_util import build, run, wasm_leg, with_sciex

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
WASM = ROOT / "target/wasm32-unknown-unknown/release"


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    d = tmp_path_factory.mktemp("codice")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "eng"), str(WASM / "mzlab_wasm.wasm"))
    with_sciex(d)   # the engine has no .wiff reader: the `sciex` module opens the pair
    subprocess.run([sys.executable, str(ROOT / "tools" / "wiff_mixed_pi.py"), str(d / "ref")], check=True, capture_output=True)
    return d


def engine(work, c):
    pair = [work / "ref" / "mistopi.wiff", work / "ref" / "mistopi.wiff.scan"]
    return subprocess.run(["node", str(ROOT / "tests" / "mzidx_nativo_node.js"), str(work / "eng"), str(work / f"s{c}.mzidx"), str(c), "mistopi.wiff", *map(str, pair)],
                          cwd=ROOT, capture_output=True, encoding="utf-8")


def test_a_scan_type_the_old_engine_reader_refused_is_read_through_the_module(work):
    # the engine has no .wiff reader: sample 2 (code 6, precursor ion) is indexed from the `sciex` module as the app reads it, not refused
    p = engine(work, 1)
    assert p.returncode == 0 and '"scans":12' in p.stdout and "err.file" not in p.stderr, (p.returncode, p.stdout[-500:], p.stderr[-1500:])


def test_the_module_reads_the_full_scan_sample(work):
    p = engine(work, 0)
    assert p.returncode == 0, p.stderr[-1500:]
