"""chrom.transitions@2 on a trace with a one-point spike: `flow_transitions` of the flowtab .wasm (through Node, as the page calls it) gives the bytes of `mzlab-cli flow run`,
and both list the two real peaks of the channel (2.0 and 4.0 min) that the spike at 5.0 min used to hide from the candidates. Synthetic mzML from tools/dati_sintetici.
Skipped without cargo, wasm-bindgen, node or numpy on a local machine; in CI it fails instead."""
import json
import os
import shutil
import sys
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
# skipped on a machine without the tools, but never silently in CI: there it must run
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")

TABLE = "name;q1;q3;polarity;rt;rt_window;isomer_group\nparent;237.1;194.1;+;;;\n"
SAMPLES = {"a.mzML": 1.0, "b.mzML": 0.5}


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


def write_mzml(path, scale):
    """One SRM channel, 0-8 min at 0.02 min: peaks at 2.0 and 4.0 min and a one-point spike (1e5 counts) at 5.0 min."""
    np = pytest.importorskip("numpy") if not CI else __import__("numpy")
    import dati_sintetici as d
    t = np.arange(401) * 0.02
    y = 100.0 + 5.0 * np.sin(np.arange(401) * 1.7) + scale * (2e4 * np.exp(-0.5 * ((t - 2.0) / 0.06) ** 2) + 1e4 * np.exp(-0.5 * ((t - 4.0) / 0.06) ** 2))
    y[250] += 1e5
    pol = '<cvParam cvRef="MS" accession="MS:1000130" name="positive scan" value=""/>'
    srm = "SRM SIC Q1=237.1 Q3=194.1 sample=1 period=1 experiment=1 transition=0 ce=20 name=parent"
    d._write(path, [], [d._chrom(0, "TIC", t, y), d._chrom(1, srm, t, y, pol)])


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("flowtab")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_tab")))
    return d


@pytest.fixture(scope="module")
def files(tmp_path_factory):
    d = tmp_path_factory.mktemp("in")
    for name, scale in SAMPLES.items():
        write_mzml(d / name, scale)
    (d / "table.csv").write_text(TABLE, encoding="utf-8")
    return d


def wasm(pkg, files, params):
    return run("node", str(ROOT / "tests" / "flowtab_transitions_node.js"), str(pkg / "pkg"), json.dumps(params), str(files / "table.csv"), *[str(files / n) for n in SAMPLES]).stdout


def native(files, tmp_path, params):
    plan = {"format": "mzflow/2", "inputs": [{"name": n, "type": "mzml"} for n in SAMPLES],
            "steps": [{"id": "tr", "step": "chrom.transitions@2", "in": {"source": ["file:" + n for n in SAMPLES]}, "params": {**params, "transitions": TABLE}}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(files), "--out", str(tmp_path / "out"))
    return (tmp_path / "out" / "tr.csv").read_text(encoding="utf-8")


def test_wasm_and_cli_list_both_peaks_beside_the_spike(pkg, files, tmp_path):
    params = {"output": "candidates", "smooth": 3, "min_points": 5}
    got = wasm(pkg, files, params)
    assert got == native(files, tmp_path, params)
    rows = [line.split(",") for line in got.splitlines()[1:]]
    # the candidate column is 8th (after the seven row columns); its apex_rt follows
    apex = sorted(float(r[8]) for r in rows)
    assert len(apex) == 2 and abs(apex[0] - 2.0) < 0.05 and abs(apex[1] - 4.0) < 0.05, got
