"""The Centroid box of the `.wiff` load (docs/agenti/wiff-sample-choice.md): the mzML of a synthetic sample (tools/wiff_riferimento.py) that the site's engine writes with the box
ticked (`native_to_mzml(.., centroid = true)`, through Node) is the same spectra bytes as `mzlab-cli file convert --peaks mzlab`, and with the box off it is the same as the plain
`file convert` (profile kept). The two choices differ, and the centroided file has fewer points. Skipped without cargo, wasm-bindgen or node; in CI a missing tool fails."""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from cargo_util import build, cli_argv, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    d = tmp_path_factory.mktemp("wiff_centroid")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "eng"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")))
    build("-p", "mzlab-cli")
    subprocess.run([sys.executable, str(ROOT / "tools" / "wiff_riferimento.py"), str(d / "in")], check=True, capture_output=True)
    return d


def pairs(work):
    return sorted(p for p in (work / "in").glob("*.wiff") if p.with_name(p.name + ".scan").exists())


def site(work, wiff: Path, out: Path, centroid: bool):
    env = {**os.environ, "MZLAB_CENTROID": "1" if centroid else "0"}
    p = subprocess.run(["node", str(ROOT / "tests" / "mzml_nativo_node.js"), str(work / "eng"), str(out), "0", str(wiff), str(wiff) + ".scan"], capture_output=True, encoding="utf-8", env=env)
    if p.returncode:
        assert "error_key" in p.stderr + p.stdout, p.stderr      # a sample the engine refuses by name (a variant the readers module reads) has no engine mzML to compare
        return None
    return out.read_bytes()


def app(work, wiff: Path, tag: str, *extra: str):
    out = work / tag
    p = subprocess.run(cli_argv("file", "convert", str(wiff), "--out", str(out), "--fresh", "--workers", "1", *extra), cwd=ROOT, capture_output=True, encoding="utf-8")
    made = sorted(out.glob("*.mzML")) if p.returncode == 0 else []
    return p, (made[0].read_bytes() if len(made) == 1 else b"")      # only a pair that gives ONE mzML (one sample, named as the engine's sample 0) is compared


SPECTRUM = re.compile(rb"<spectrum [^>]*>.*?</spectrum>", re.S)
ARRAYS = re.compile(rb"<binaryDataArrayList.*?</binaryDataArrayList>", re.S)


def spectra(b: bytes):
    """Each spectrum's id, point count and data arrays: the CLI writes an indexedmzML around the same spectra the engine writes in a plain mzML, so the wrapper is not compared."""
    return [(re.search(rb' id="[^"]*"', x).group(0), re.search(rb'defaultArrayLength="(\d+)"', x).group(1), ARRAYS.search(x).group(0)) for x in SPECTRUM.findall(b)]


def points(b: bytes) -> int:
    return sum(int(x[1]) for x in spectra(b))


def test_the_box_on_is_peaks_mzlab_and_off_is_the_plain_convert_byte_for_byte(work):
    seen = 0
    for wiff in pairs(work):
        p0, plain = app(work, wiff, "plain" + wiff.stem)
        p1, cen = app(work, wiff, "cen" + wiff.stem, "--peaks", "mzlab")
        if p0.returncode or p1.returncode or not plain or not cen:
            continue      # a pair the CLI does not convert (a refused variant) has nothing to compare
        off, on = site(work, wiff, work / f"s0-{wiff.stem}.mzML", False), site(work, wiff, work / f"s1-{wiff.stem}.mzML", True)
        if off is None or on is None:
            continue
        assert spectra(off) == spectra(plain), wiff.name
        assert spectra(on) == spectra(cen), wiff.name
        if points(plain) > 0:
            assert points(cen) < points(plain), wiff.name
        seen += 1
    assert seen > 0
