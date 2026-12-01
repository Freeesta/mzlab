"""The optical rows of an mzML read their terms like a spectrum, in the browser and in the app: `chrom.uv_peaks` over twin files (terms from a param group, single-quoted
attributes, a time in milliseconds, the matrix as one `dad_matrix` array) gives, from the flowtab .wasm (through Node) and from `mzlab-cli flow run`, the bytes of the inline
minute file; a file that does not say its number type is `err.file.mzmlPrecision` on both. Skipped without cargo, wasm-bindgen or node, never in CI."""
import base64
import json
import math
import os
import shutil
import struct
import zlib

import pytest
from cargo_util import ROOT, cli, run, wasm_module

TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")

WL = [250.0, 252.0, 254.0, 256.0, 258.0]
NT = 80
DEFAULTS = {"wavelength_nm": 254, "band_nm": 4, "broad": False, "broad_min_s": 30, "broad_max_s": 300, "broad_snr": 8}


def absorbance(i):
    t = i * 0.025  # minutes
    return [100.0 * math.exp(-((t - 1.0) / 0.05) ** 2 / 2) * (1.0 if w == 254.0 else 0.2) + 0.5 for w in WL]


def b64(vals, zipped=False):
    raw = struct.pack(f"<{len(vals)}d", *vals)
    return base64.b64encode(zlib.compress(raw) if zipped else raw).decode()


def terms(style, acc, zipped):
    if style == "group":
        return f'<referenceableParamGroupRef ref="{"gz" if zipped else "plain"}"/><cvParam accession="{acc}"/>'
    z = '<cvParam accession="MS:1000574"/>' if zipped else ""
    return f'<cvParam accession="MS:1000523"/>{z}<cvParam accession="{acc}"/>'


GROUPS = ('<referenceableParamGroupList count="2"><referenceableParamGroup id="plain"><cvParam accession="MS:1000523"/></referenceableParamGroup>'
          '<referenceableParamGroup id="gz"><cvParam accession="MS:1000523"/><cvParam accession="MS:1000574"/></referenceableParamGroup></referenceableParamGroupList>')


def rows(style, zipped):
    out = []
    for i in range(NT):
        t = (f'<cvParam accession="MS:1000016" value="{i * 0.025 * 60000}" unitName="millisecond"/>' if style == "millis"
             else f'<cvParam accession="MS:1000016" value="{i * 0.025}" unitName="minute"/>')
        out.append(f'<spectrum index="{i}" id="uv={i}" defaultArrayLength="{len(WL)}"><cvParam accession="MS:1000804"/>{t}<binaryDataArrayList count="2">'
                   f'<binaryDataArray encodedLength="1">{terms(style, "MS:1000617", zipped)}<binary>{b64(WL, zipped)}</binary></binaryDataArray>'
                   f'<binaryDataArray encodedLength="1">{terms(style, "MS:1000515", zipped)}<binary>{b64(absorbance(i), zipped)}</binary></binaryDataArray>'
                   '</binaryDataArrayList></spectrum>')
    return "".join(out)


def spectra(style, zipped=False, precision=True):
    xml = f'<mzML>{GROUPS}<run><spectrumList count="{NT}">{rows(style, zipped)}</spectrumList></run></mzML>'
    if not precision:
        xml = xml.replace('<cvParam accession="MS:1000523"/>', "")
    return xml.replace('"', "'") if style == "single" else xml


def matrix(style, precision=True):
    flat = [v for i in range(NT) for v in absorbance(i)]
    user = "".join(f'<userParam name="{k}" value="{v}"/>' for k, v in [("wl_start", 250), ("wl_stop", 258), ("wl_step", 2), ("n_rt", NT), ("n_wl", len(WL)), ("rt_start", 0), ("rt_stop", (NT - 1) * 0.025)])
    head = '<referenceableParamGroupRef ref="gz"/>' if style == "group" else '<cvParam accession="MS:1000523"/><cvParam accession="MS:1000574"/>'
    xml = (f'<mzML>{GROUPS}<run><chromatogramList count="1"><chromatogram index="0" id="PDA" defaultArrayLength="{NT}"><binaryDataArrayList count="1">'
           f'<binaryDataArray encodedLength="1">{head}<cvParam accession="MS:1000786" value="dad_matrix"/>{user}<binary>{b64(flat, True)}</binary></binaryDataArray>'
           '</binaryDataArrayList></chromatogram></chromatogramList></run></mzML>')
    if not precision:
        xml = xml.replace('<cvParam accession="MS:1000523"/>', "")
    return xml.replace('"', "'") if style == "single" else xml


VARIANTS = {
    "inline": spectra("inline"), "inline-zlib": spectra("inline", True), "group": spectra("group"), "group-zlib": spectra("group", True),
    "single": spectra("single"), "millis": spectra("millis"),
    "matrix": matrix("inline"), "matrix-group": matrix("group"), "matrix-single": matrix("single"),
}


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("flowtab")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_tab")))
    return d / "pkg"


def wasm(pkg, tmp_path, xml):
    tmp_path.mkdir(parents=True, exist_ok=True)
    f = tmp_path / "run.mzML"
    f.write_text(xml, encoding="utf-8")
    return json.loads(run("node", str(ROOT / "tests" / "flowtab_uv_node.js"), str(pkg), json.dumps(DEFAULTS), str(f)).stdout)


def native(tmp_path, xml):
    d = tmp_path / "in"
    d.mkdir(parents=True, exist_ok=True)
    (d / "run.mzML").write_text(xml, encoding="utf-8")
    plan = {"format": "mzflow/2", "inputs": [{"name": "run.mzML", "type": "mzml"}],
            "steps": [{"id": "uv", "step": "chrom.uv_peaks@1", "in": {"source": ["file:run.mzML"]}, "params": {}}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = tmp_path / "out"
    try:
        cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(d), "--out", str(out))
    except Exception as e:
        return {"error": str(e)}
    return {"csv": (out / "uv.csv").read_text(encoding="utf-8")}


@pytest.fixture(scope="module")
def inline_csv(pkg, tmp_path_factory):
    got = wasm(pkg, tmp_path_factory.mktemp("base"), VARIANTS["inline"])["csv"]
    assert got.count("\n") >= 2, f"the inline file has a peak to compare: {got!r}"
    return got


@pytest.mark.parametrize("name", list(VARIANTS))
def test_twins_give_the_inline_bytes_on_both_halves(pkg, tmp_path, inline_csv, name):
    w = wasm(pkg, tmp_path / "w", VARIANTS[name])
    assert w == native(tmp_path / "n", VARIANTS[name])
    assert w["csv"].split("\n", 1)[1].replace("run.mzML", "") == inline_csv.split("\n", 1)[1].replace("run.mzML", "")


@pytest.mark.parametrize("xml", [spectra("inline", precision=False), matrix("inline", precision=False)], ids=["rows", "matrix"])
def test_a_missing_precision_term_is_the_same_error_on_both_halves(pkg, tmp_path, xml):
    w, n = wasm(pkg, tmp_path / "w", xml), native(tmp_path / "n", xml)
    assert "err.file.mzmlPrecision" in w["error"] and "err.file.mzmlPrecision" in n["error"]
