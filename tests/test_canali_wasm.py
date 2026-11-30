"""`api/channels` of the engine .wasm (mzlab-wasm, through Node) gives the same bytes as `mzlab-cli file channels` (the same core functions) on public synthetic files:
the MSn infusion of the repository, an SRM acquisition, an SRM + product-ion one and a twin pair of one SRM chromatogram whose array terms come from a param group in single quotes with
the time in milliseconds (read like the same file with inline terms in minutes). Skipped without cargo, wasm-bindgen or node on a machine; in CI it fails."""
import base64
import json
import os
import shutil
import struct
import sys
import zlib
from pathlib import Path

import numpy as np
import pytest
from cargo_util import build, build_example, cli, example, run

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import dati_sintetici as ds

MSN = ROOT / "tests" / "golden" / "ref" / "msntree_rotta" / "msn.mzML"
TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
# skipped on a machine without the tools, but never silently in CI: there it must run
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


TIMES = [0.125, 0.25, 0.375, 0.5, 0.625, 0.75]
COUNTS = [1.0, 2.0, 900.0, 300.0, 40.0, 5.0]


def zarray(values):
    return base64.b64encode(zlib.compress(struct.pack(f"<{len(values)}f", *values))).decode()


def srm_twin(path, *, group, quote, unit, factor):
    """One six-point SRM chromatogram, 32-bit float + zlib: the terms inline or in a param group, double or single quotes, time in `unit`."""
    flt = '<cvParam cvRef="MS" accession="MS:1000521" name="32-bit float"/><cvParam cvRef="MS" accession="MS:1000574" name="zlib compression"/>'
    head = f'<referenceableParamGroupList count="1"><referenceableParamGroup id="g">{flt}</referenceableParamGroup></referenceableParamGroupList>' if group else ""
    terms = '<referenceableParamGroupRef ref="g"/>' if group else flt
    text = (
        f'<?xml version="1.0"?><mzML>{head}<run id="r"><chromatogramList count="1">'
        '<chromatogram index="0" id="SRM SIC Q1=300.1 Q3=150.2 CE=20" defaultArrayLength="6"><binaryDataArrayList count="2">'
        f'<binaryDataArray>{terms}<cvParam cvRef="MS" accession="MS:1000595" name="time array" unitAccession="{unit[0]}" unitName="{unit[1]}"/><binary>{zarray([t * factor for t in TIMES])}</binary></binaryDataArray>'
        f'<binaryDataArray>{terms}<cvParam cvRef="MS" accession="MS:1000515" name="intensity array"/><binary>{zarray(COUNTS)}</binary></binaryDataArray>'
        "</binaryDataArrayList></chromatogram></chromatogramList></run></mzML>\n"
    )
    path.write_text(text.replace('"', "'") if quote else text, encoding="utf-8")


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    d = tmp_path_factory.mktemp("canali")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    build("-p", "mzlab-cli")
    build_example("mzlab-core", "mzidx")
    ds.mrm(d / "srm.mzML", 2.0e5, np.random.default_rng(7), 1)
    ds.mixed_mrm_epi(d / "srm_epi.mzML", np.random.default_rng(7))
    srm_twin(d / "srm_inline.mzML", group=False, quote=False, unit=("UO:0000031", "minute"), factor=1.0)
    srm_twin(d / "srm_twin.mzML", group=True, quote=True, unit=("UO:0000028", "millisecond"), factor=60000.0)
    return d


def files(work):
    return [MSN, work / "srm.mzML", work / "srm_epi.mzML", work / "srm_inline.mzML", work / "srm_twin.mzML"]


def wasm_channels(work, mzml):
    idx = work / (mzml.stem + ".mzidx")
    example("mzlab-core", "mzidx", str(mzml), str(idx))
    plan = work / "plan.json"
    plan.write_text(json.dumps([{"op": "idxopen", "slot": 0, "name": mzml.name}, {"op": "canali", "slot": 0, "name": mzml.name}]), encoding="utf-8")
    out = json.loads(run("node", str(ROOT / "tests" / "rotte_wasm_node.js"), str(work / "pkg"), str(idx), str(mzml), str(plan)).stdout)
    assert "s" in out[1], out[1]
    return out[1]["s"]


@pytest.mark.parametrize("which", [0, 1, 2, 3, 4])
def test_wasm_and_cli_give_the_same_channels(work, which):
    mzml = files(work)[which]
    got = wasm_channels(work, mzml)
    want = cli("file", "channels", str(mzml)).stdout
    assert got.strip() == want.strip()
    doc = json.loads(got)
    assert doc["schema"] == "channels/1" and doc["channels"]


def test_the_param_group_millisecond_twin_has_the_channel_of_the_inline_minute_file(work):
    """The twin lists the same channel with the same time range as the inline file (not 1e125, not minutes x 60000), in the CLI and in the .wasm."""
    inline, twin = (json.loads(wasm_channels(work, work / n)) for n in ("srm_inline.mzML", "srm_twin.mzML"))
    assert [c["id"] for c in twin["channels"]] == [c["id"] for c in inline["channels"]] == ["SRM SIC Q1=300.1 Q3=150.2 CE=20"]
    assert twin["channels"] == inline["channels"]
