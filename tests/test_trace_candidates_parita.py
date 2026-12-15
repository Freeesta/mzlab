"""The chromatographic candidates of a small XIC (`mzlab_core::peakq::candidates`, #4766) told alike on the site (mzlab-wasm `trace_candidates` through Node,
the function of `peaks-worker.js` behind the XIC lens and the map) and in the app/CLI (`mzlab-cli peak candidates`): the same `trace-candidates/1` bytes on
invented traces (a peak with a spike, a spike alone on zero, plain noise, a peak across an acquisition gap, a difference trace). Skipped on a machine without
cargo, wasm-bindgen or node, never in CI."""
import math
import subprocess

import pytest
from cargo_util import ROOT, build, cli_bin, run, wasm_leg

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


NODE = """const w = require(process.argv[2]), fs = require("fs");
const rows = fs.readFileSync(process.argv[3], "utf8").trim().split("\\n").slice(1).map(l => l.split(",").map(Number));
const n = v => (v === "" ? NaN : Number(v)), a = process.argv;
process.stdout.write(w.trace_candidates(Float64Array.from(rows.map(r => r[0])), Float64Array.from(rows.map(r => r[1])),
  Float64Array.from([n(a[4]), n(a[5]), n(a[6])])) + "\\n");"""


def ripple(i):
    return ((i * 7919) % 13) - 6


def traces():
    rt = [round(i * 0.01, 4) for i in range(400)]
    gauss = lambda at, s, h: [h * math.exp(-((t - at) ** 2) / (2 * s * s)) for t in rt]
    peak = [round(100 + ripple(i) + g, 3) for i, g in enumerate(gauss(2.0, 0.04, 1500))]
    peak[90] = 5000
    lone = [0.0] * 400
    lone[200] = 800
    noise = [round(300 + 3 * ripple(i), 3) for i in range(400)]
    gap_rt = [round(t + (0.3 if i > 200 else 0), 4) for i, t in enumerate(rt)]
    gap = [round(100 + ripple(i) + 3000 * math.exp(-((t - 2.15) ** 2) / (2 * 0.1 ** 2)), 3) for i, t in enumerate(gap_rt)]
    diff = [round(10 * math.sin(i / 9), 3) for i in range(400)]
    return {"peak": (rt, peak), "lone": (rt, lone), "noise": (rt, noise), "gap": (gap_rt, gap), "diff": (rt, diff)}


CASES = [  # trace, min_sn, min_points, max_gap ("" = default)
    ("peak", "", "", ""),
    ("peak", "50", "", ""),
    ("lone", "", "", ""),
    ("noise", "", "", ""),
    ("gap", "", "", ""),
    ("gap", "", "", "40"),
    ("diff", "", "", ""),
    ("peak", "", "400", ""),
]


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    d = tmp_path_factory.mktemp("cand")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    build("-p", "mzlab-cli")
    for name, (rt, y) in traces().items():
        (d / f"{name}.csv").write_text("rt,y\n" + "\n".join(f"{a},{b}" for a, b in zip(rt, y)) + "\n", encoding="utf-8")
    (d / "w.js").write_text(NODE, encoding="utf-8")
    return d


@pytest.mark.parametrize("case", CASES, ids=lambda c: "-".join(x or "_" for x in c))
def test_site_and_cli_give_the_same_candidates(work, case):
    name, sn, pts, gap = case
    csv = str(work / f"{name}.csv")
    site = run("node", str(work / "w.js"), str(work / "pkg" / "mzlab_wasm.js"), csv, sn, pts, gap).stdout
    args = [str(cli_bin()), "peak", "candidates", csv]
    for k, v in (("min_sn", sn), ("min_points", pts), ("max_gap", gap)):
        args += ["--set", f"{k}={v}"] if v else []
    p = subprocess.run(args, cwd=ROOT, capture_output=True, encoding="utf-8")
    assert p.returncode == 0, p.stderr
    assert p.stdout == site, (p.stdout, site)
    if case == CASES[0]:
        assert site.count('"scans"') == 1 and '"reason":"spike"' in site, site
    if name == "lone":
        assert '"candidates":[]' in site, site
    if name == "diff":
        assert '"state":"signed"' in site, site
