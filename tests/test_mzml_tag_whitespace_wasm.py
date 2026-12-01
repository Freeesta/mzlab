"""An mzML that breaks the line (or tabs) after `<spectrum` is indexed like the same file with a space: the engine .wasm (`build_mzidx_native`, what the site writes in
OPFS) gives the same scan and peak counts for the twins and the same `.mzidx` bytes as `mzlab-cli file index` for each file. Skipped without cargo, wasm-bindgen, node or
numpy; in CI (GITHUB_ACTIONS) those are required and a missing one fails."""
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from cargo_util import build, cli, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    try:
        import numpy as np
    except ImportError:
        if CI:
            pytest.fail("numpy must be installed in CI: tools/dati_sintetici.py needs it")
        pytest.skip("numpy not available")
    import dati_sintetici as d
    w = tmp_path_factory.mktemp("mzml_ws")
    d.full_scan(w / "base.mzML", 3.0, np.random.default_rng(5))
    text = (w / "base.mzML").read_text(encoding="utf-8")
    assert "<spectrum " in text
    # the file with the indexList stripped (the walk) and its twins; the tag name is followed by LF, a tab or CRLF
    text = re.sub(r"<indexList .*?</indexList>", "", text, flags=re.S)
    text = re.sub(r"<indexListOffset>.*?</indexListOffset>", "", text, flags=re.S)
    for name, sep in (("space", " "), ("lf", "\n"), ("tab", "\t"), ("crlf", "\r\n")):
        (w / f"{name}.mzML").write_bytes(re.sub(r"<spectrum ", f"<spectrum{sep}", text).encode("utf-8"))
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(w / "eng"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")))
    build("-p", "mzlab-cli")
    return w


# the route of the site (idx-worker.js): `prepare_upload` reads the scan table, `build_mzidx` writes the .mzidx
NODE = """const [dir, mzml, out] = process.argv.slice(2);
const w = require(dir + '/mzlab_wasm.js'), fs = require('fs'), b = fs.readFileSync(mzml), fd = fs.openSync(out, 'w');
const read = (o, n) => b.subarray(o, o + n);
const p = Array.from(w.prepare_upload(b.length, read, require('path').basename(mzml), undefined, undefined, 0));
const stats = w.build_mzidx(b.length, read, (o, d) => fs.writeSync(fd, d, 0, d.length, o), p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7], 256, undefined, undefined, 0, undefined);
fs.closeSync(fd); process.stdout.write(stats);"""


def wasm_index(work, name):
    out = work / f"{name}.wasm.mzidx"
    (work / "run.js").write_text(NODE, encoding="utf-8")
    p = subprocess.run(["node", str(work / "run.js"), str(work / "eng"), str(work / f"{name}.mzML"), str(out)], capture_output=True, encoding="utf-8")
    assert p.returncode == 0, p.stderr[-1500:]
    return json.loads(p.stdout), out.read_bytes()


def cli_index(work, name):
    cache = work / f"cache_{name}"
    key = json.loads(cli("file", "index", str(work / f"{name}.mzML"), "--cache", str(cache)).stdout)["files"][0]["key"]
    return (cache / key).read_bytes()


@pytest.mark.parametrize("name", ["space", "lf", "tab", "crlf"])
def test_the_wasm_index_is_the_cli_index_whatever_follows_the_tag_name(work, name):
    stats, wasm = wasm_index(work, name)
    assert stats["scans"] > 1
    assert wasm == cli_index(work, name)


def test_the_twins_have_the_same_scans_and_peaks(work):
    base = wasm_index(work, "space")[0]
    for name in ("lf", "tab", "crlf"):
        s = wasm_index(work, name)[0]
        assert (s["scans"], s["peaks"]) == (base["scans"], base["peaks"]), name
