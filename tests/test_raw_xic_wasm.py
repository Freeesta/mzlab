"""`raw xic` in the site: the lazy .wasm `rawxic` (mzlab-rawxic-wasm, through Node: `raw_xic(size, read, pol, query)`, the call rust-raw.js makes for the route
`/api/rawxic` over the .mzidx of OPFS) gives the same members and the same rows, byte for byte, as `mzlab-cli raw xic` on the synthetic files of
`tools/dati_sintetici.py` (full scan, profile, MS2, alternating polarity); a question the route refuses has the same `error_key` in both. The desktop answers
the same route (`crates/mzlab-desktop/tests/parity_routes.rs`). Skipped on a machine without cargo, wasm-bindgen, node or numpy; in CI (GITHUB_ACTIONS)
those are required and a missing one fails. Run by the `rest` shards of test.yml."""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from cargo_util import CI, build, cli, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()

NODE = """const [dir, idxPath, pol, ...queries] = process.argv.slice(2);
const { raw_xic } = require(dir + '/mzlab_rawxic_wasm.js'), fs = require('fs');
const b = fs.readFileSync(idxPath), read = (off, len) => new Uint8Array(b.subarray(off, off + len));
const out = queries.map(q => { try { return { s: raw_xic(b.length, read, Number(pol), q) }; } catch (x) { return { e: String(x) }; } });
process.stdout.write(JSON.stringify(out));"""
# `/api/xicions` (`trace xic --ions`): the same call through `xic_ions`, the route of the ion scale of a trace
NODE_TRACE = NODE.replace("raw_xic", "xic_ions")
# the CLI flags of `trace xic` and the route query of the same question (`tol` is the half-window in Da of each ion)
TRACE_ASKS = [
    (["--mz", "229.1,305.3", "--da", "0.3", "--ions", "--scan-type", "sim", "--set", "dwell_ms=5"], "mz=229.1,305.3&tol=0.3,0.3&ions=1&scan_type=sim&dwell_ms=5"),
    (["--mz", "229.1", "--da", "0.3", "--ions", "--scan-type", "q1", "--set", "scan_s=2", "--set", "step_da=0.1", "--set", "mass_lo=100", "--set", "mass_hi=200"], "mz=229.1&tol=0.3&ions=1&scan_type=q1&scan_s=2&step_da=0.1&mass_lo=100&mass_hi=200"),
    (["--mz", "229.1", "--da", "0.3", "--smooth", "3", "--ions", "--scan-type", "sim", "--set", "dwell_ms=5"], "mz=229.1&tol=0.3&smooth=3&ions=1&scan_type=sim&dwell_ms=5"),
    # no method time: the data estimate when the quantum is accepted, else no factor (the ions arrays are null)
    (["--mz", "229.1", "--da", "0.3", "--ions"], "mz=229.1&tol=0.3&ions=1"),
]
TRACE_BAD = [
    ("mz=229.1&tol=0.3", "err.raw.xic.param"),  # no ions=1: the route exists for the ion scale
    ("mz=229.1&tol=0.3,0.3&ions=1", "err.raw.xic.param"),  # one half-window per ion
    ("mz=229.1&tol=0.3&ions=1&scan_type=ms", "err.raw.xic.param"),
    ("mz=229.1&tol=0.3&ions=1&fill_ms=-1", "err.raw.xic.param"),
    ("mz=229.1&tol=0.3&ions=1&smooth=4", "err.raw.xic.param"),
]
# the CLI flags and the route query of the same question
ASKS = [
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3"], "mz=229.1&rt=6,8&da=0.3"),
    (["--mz", "305.3,500", "--rt", "13.5,16"], "mz=305.3,500&rt=13.5,16"),
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3", "--set", "min_sn=50,min_points=5,alpha=0.01"], "mz=229.1&rt=6,8&da=0.3&min_sn=50&min_points=5&alpha=0.01"),
    # the optional shape gates: a peak that misses one stays a forced `trace` with its numbers and `shape_checks`; all 0 = off = the plain bytes
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3", "--set", "min_half=500"], "mz=229.1&rt=6,8&da=0.3&min_half=500"),
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3", "--set", "max_fwhm=0.001,max_asym=1.001"], "mz=229.1&rt=6,8&da=0.3&max_fwhm=0.001&max_asym=1.001"),
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3", "--set", "min_half=0,max_fwhm=0,max_asym=0"], "mz=229.1&rt=6,8&da=0.3&min_half=0&max_fwhm=0&max_asym=0"),
    (["--mz", "229.0", "--rt", "6,8", "--da", "0.1", "--mz-offset", "0.1"], "mz=229.0&rt=6,8&da=0.1&mz_offset=0.1"),
    # the opt-in ion scale: a scan type named, its method value, the factor and the ions_* keys of the row
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3", "--ions", "--scan-type", "sim", "--set", "dwell_ms=5"], "mz=229.1&rt=6,8&da=0.3&ions=1&scan_type=sim&dwell_ms=5"),
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3", "--ions", "--scan-type", "q1", "--set", "scan_s=2,step_da=0.1,mass_lo=100,mass_hi=200"], "mz=229.1&rt=6,8&da=0.3&ions=1&scan_type=q1&scan_s=2&step_da=0.1&mass_lo=100&mass_hi=200"),
    (["--mz", "229.1", "--rt", "6,8", "--da", "0.3", "--ions"], "mz=229.1&rt=6,8&da=0.3&ions=1"),
]
# questions both refuse: the same error key
MANY = ",".join(str(100 + i * 0.01) for i in range(1001))  # one more than rawxic::MAX_MASSES
BAD = [
    (["--mz", "229.1", "--rt", "8,6"], "mz=229.1&rt=8,6", "err.raw.xic.param"),
    (["--mz", "229.1", "--rt", "6,8", "--da", "0"], "mz=229.1&rt=6,8&da=0", "err.raw.xic.param"),
    (["--mz", MANY, "--rt", "6,8"], f"mz={MANY}&rt=6,8", "err.raw.xic.many"),
    (["--mz", "229.1", "--rt", "6,8", "--ions", "--scan-type", "ms"], "mz=229.1&rt=6,8&ions=1&scan_type=ms", "err.raw.xic.param"),
    (["--mz", "229.1", "--rt", "6,8", "--ions", "--set", "fill_ms=-1"], "mz=229.1&rt=6,8&ions=1&fill_ms=-1", "err.raw.xic.param"),
    # a bad gate value: max_asym is 0 (off) or at least 1, min_half a whole count
    (["--mz", "229.1", "--rt", "6,8", "--set", "max_asym=0.5"], "mz=229.1&rt=6,8&max_asym=0.5", "err.raw.xic.param"),
    (["--mz", "229.1", "--rt", "6,8", "--set", "min_half=1.5"], "mz=229.1&rt=6,8&min_half=1.5", "err.raw.xic.param"),
    (["--mz", "229.1", "--rt", "6,8", "--set", "max_fwhm=-1"], "mz=229.1&rt=6,8&max_fwhm=-1", "err.raw.xic.param"),
]


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    try:
        import numpy as np
    except ImportError:
        if CI:
            pytest.fail("numpy must be installed in CI: tools/dati_sintetici.py needs it")
        pytest.skip("numpy not available")
    import dati_sintetici as d
    w = tmp_path_factory.mktemp("raw_xic")
    r = np.random.default_rng(5)
    d.full_scan(w / "FS.mzML", 3.0, r)
    d.full_scan_profile(w / "FS_profile.mzML", 3.0, r)
    d.ms2(w / "MS2.mzML", r, 15)
    d.mixed_polarity(w / "POL.mzML", r)
    run(sys.executable, str(ROOT / "tools" / "wiff_riferimento.py"), str(w / "wiff"))
    shutil.copy(w / "wiff" / "two.wiff", w / "two.wiff")
    shutil.copy(w / "wiff" / "two.wiff.scan", w / "two.wiff.scan")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(w / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-rawxic-wasm")))
    build("-p", "mzlab-cli")
    (w / "run.js").write_text(NODE, encoding="utf-8")
    (w / "run_trace.js").write_text(NODE_TRACE, encoding="utf-8")
    return w


def answers(work, name, queries, pol=0, sample=None, script="run.js"):
    """The wasm's answers to `queries` over the index of `name` (of its sample `--sample`), with the polarity `pol` the engine's `set_polarity` takes."""
    f, cache = work / name, work / "cache"
    extra = ["--sample", sample] if sample else []
    key = json.loads(cli("raw", "cache", str(f), "--cache", str(cache), *extra).stdout)["files"][0]["key"]
    return json.loads(subprocess.run(["node", str(work / script), str(work / "pkg"), str(cache / key), str(pol), *queries], capture_output=True, encoding="utf-8", check=True).stdout)


def same_bytes(name, flags, query, got, doc):
    """The wasm's members and rows are inside the CLI document, byte for byte."""
    assert "s" in got, f"{name} {query}: {got}"
    route = got["s"]
    # the sample holds the route's members, the rows hold the route's rows after `file` and `sample`: the bytes of the CLI, not a re-serialisation
    members = route[1:route.index(',"rows":[')]
    assert members in doc, f"{name} {flags} {query}:\nwasm {route[:400]}\ncli  {doc[:800]}"
    rows = re.split(r',(?=\{"mz":)', route[route.index('"rows":[') + 8:-2])
    assert len(rows) == len(json.loads(route)["rows"]) and rows
    for row in rows:
        assert row[1:] in doc, f"{name} {flags} {query}:\nwasm {row[:400]}"
    assert json.loads(route)["rows"][0]["verdict"] in ("peak", "trace", "nothing", "no_data")


@pytest.mark.parametrize("name", ["FS.mzML", "FS_profile.mzML"])
def test_a_gated_peak_is_forced_with_its_numbers_and_the_failed_check_in_both(work, name):
    """`min_half=500` fails any real peak: the wasm row is a forced `trace` that keeps its area and names `half_pts`; with the gates off no `shape_checks` key appears."""
    on, off = answers(work, name, ["mz=229.1&rt=6,8&da=0.3&min_half=500", "mz=229.1&rt=6,8&da=0.3"])
    plain = json.loads(off["s"])["rows"][0]
    assert plain["verdict"] == "peak" and "shape_checks" not in plain, plain
    row = json.loads(on["s"])["rows"][0]
    assert row["verdict"] == "trace" and row["state"] == "forced" and "shape gate half_pts" in row["rule"], row
    assert row["area"] > 0 and any(c["name"] == "half_pts" and c["pass"] is False for c in row["shape_checks"]), row


@pytest.mark.parametrize("name", ["FS.mzML", "FS_profile.mzML", "MS2.mzML", "POL.mzML"])
def test_the_wasm_route_answers_the_members_and_rows_of_the_cli(work, name):
    for (flags, query), got in zip(ASKS, answers(work, name, [q for _, q in ASKS]), strict=True):
        same_bytes(name, flags, query, got, cli("raw", "xic", str(work / name), *flags).stdout)


@pytest.mark.parametrize("sign,pol", [("+", 1), ("-", -1)])
def test_a_polarity_is_the_same_section_in_the_wasm_and_the_cli(work, sign, pol):
    """`--polarity +|-` is the engine's `set_polarity` 1 | -1: the alternating-polarity file answers each section with the bytes of the CLI."""
    asks = ASKS[:2]
    for (flags, query), got in zip(asks, answers(work, "POL.mzML", [q for _, q in asks], pol=pol), strict=True):
        doc = cli("raw", "xic", str(work / "POL.mzML"), *flags, "--polarity", sign).stdout
        same_bytes("POL.mzML", [*flags, "--polarity", sign], query, got, doc)
    # the two sections are different questions: the answers differ
    plus, minus = (answers(work, "POL.mzML", [asks[0][1]], pol=p)[0]["s"] for p in (1, -1))
    assert plus != minus


@pytest.mark.parametrize("sample", ["1", "2"])
def test_a_sample_of_a_multi_sample_file_is_the_same_in_the_wasm_and_the_cli(work, sample):
    """`--sample ID` of a two-sample .wiff (`tools/wiff_riferimento.py`: a scan sample, an MRM sample): the index of that sample answers as the CLI does."""
    for (flags, query), got in zip(ASKS[:2], answers(work, "two.wiff", [q for _, q in ASKS[:2]], sample=sample), strict=True):
        doc = cli("raw", "xic", str(work / "two.wiff"), *flags, "--sample", sample).stdout
        same_bytes("two.wiff", [*flags, "--sample", sample], query, got, doc)


def test_a_refused_question_has_the_same_error_key(work):
    for (flags, query, key), got in zip(BAD, answers(work, "FS.mzML", [q for _, q, _ in BAD]), strict=True):
        assert json.loads(got["e"])["error_key"] == key, got
        r = cli("raw", "xic", str(work / "FS.mzML"), *flags, runner=lambda *a: subprocess.run(a, capture_output=True, encoding="utf-8"))
        doc = json.loads(r.stdout)
        assert r.returncode == 2 and doc["schema"] == "error/1" and doc["error_key"] == key, r.stdout[:300]


def trace_same_bytes(name, flags, query, got, doc):
    """The route's factor, the log of its choice and the ions of each ion are inside the CLI `trace xic --ions` document, byte for byte."""
    assert "s" in got, f"{name} {query}: {got}"
    route = got["s"]
    scale = route[len('{"ion_scale":'):route.index(',"ion_scale_choice":')]
    choice = route[route.index(',"ion_scale_choice":') + 20:route.index(',"traces":[')]
    assert f'"ion_scale":{scale}' in doc and f'"ion_scale_choice":{choice}' in doc, f"{name} {flags}:\nwasm {route[:400]}\ncli  {doc[:800]}"
    for t, piece in zip(json.loads(route)["traces"], route[route.index('"traces":[') + 10:-2].split(',{"mz":'), strict=True):
        if t["ions"] is None:
            continue
        ions = piece[piece.index('"ions":[') + 8:piece.index("]")]
        assert f'"ions":[{ions}]' in doc, f"{name} {flags}:\nwasm {ions[:200]}"


@pytest.mark.parametrize("name", ["FS.mzML", "FS_profile.mzML", "MS2.mzML", "POL.mzML"])
def test_the_wasm_ions_route_is_inside_the_cli_trace_xic(work, name):
    for (flags, query), got in zip(TRACE_ASKS, answers(work, name, [q for _, q in TRACE_ASKS], script="run_trace.js"), strict=True):
        doc = cli("trace", "xic", str(work / name), *flags).stdout
        trace_same_bytes(name, flags, query, got, doc)
    # the CLI and the wasm answer the same `ion_scale` for the same question, also as the columns of the CSV
    flags, query = TRACE_ASKS[0]
    got = answers(work, name, [query], script="run_trace.js")[0]["s"]
    rows = cli("trace", "xic", str(work / name), *flags, "--format", "csv").stdout.splitlines()
    head = rows[0].split(",")
    for t in json.loads(got)["traces"]:
        if t["ions"] is None:
            assert not any(h.startswith("ions:") for h in head)
            continue
        col = head.index(f"ions:{t['mz']:g}")
        assert [float(r.split(",")[col]) for r in rows[1:]] == t["ions"]


def test_a_refused_ions_question_has_an_error_key(work):
    for (query, key), got in zip(TRACE_BAD, answers(work, "FS.mzML", [q for q, _ in TRACE_BAD], script="run_trace.js"), strict=True):
        assert json.loads(got["e"])["error_key"] == key, got
    # the CLI refuses a method value without --ions with its own usage key, an unknown scan type or a bad number with exit 2
    for flags in (["--set", "fill_ms=3"], ["--ions", "--scan-type", "ms"], ["--ions", "--set", "fill_ms=-1"]):
        r = cli("trace", "xic", str(work / "FS.mzML"), "--mz", "229.1", "--da", "0.3", *flags, runner=lambda *a: subprocess.run(a, capture_output=True, encoding="utf-8"))
        assert r.returncode == 2, (flags, r.stdout[:300])
