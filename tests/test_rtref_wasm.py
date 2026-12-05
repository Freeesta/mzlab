"""`api/xic` with `rtref=` and `api/rtref` of the engine .wasm (mzlab-wasm, through Node, the generic `route` the site calls) give the same trace, token
for token, and the same evidence as `mzlab-cli trace xic --rt-ref` on a public synthetic full-scan file: an applied shift, a search too narrow (no
shift), and with an m/z offset in force. Skipped without cargo, wasm-bindgen or node on a local machine only; in CI the wasm leg fails instead."""
import json
import re
import sys
from pathlib import Path

import numpy as np
import pytest
from cargo_util import build, build_example, cli, example, run, wasm_leg

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import dati_sintetici as ds

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()

ION, TOL = "229.1", "0.4"


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    d = tmp_path_factory.mktemp("rtref")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    build("-p", "mzlab-cli")
    build_example("mzlab-core", "mzidx")
    ds.full_scan(d / "scan.mzML", 10.0, np.random.default_rng(7))
    example("mzlab-core", "mzidx", str(d / "scan.mzML"), str(d / "scan.mzidx"))
    return d


def wasm_route(work, path, query):
    plan = [{"op": "idxopen", "slot": 0, "name": "scan.mzML"}, {"op": "route", "slot": 0, "path": path, "query": query}]
    (work / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = json.loads(run("node", str(ROOT / "tests" / "rotte_wasm_node.js"), str(work / "pkg"), str(work / "scan.mzidx"), str(work / "scan.mzML"), str(work / "plan.json")).stdout)
    assert "s" in out[1], out[1]
    return out[1]["s"]


def tokens(text, key):
    body = re.search(rf'"{key}":\[(.*?)\]', text).group(1)
    return body.split(",") if body else []


def evidence(text):
    """`"rt_shift_min":S,"rt_ref":{...}` of an output, up to its status."""
    return re.search(r'("rt_shift_min":.*?"status":"[a-z_]+")', text).group(1)


@pytest.mark.parametrize("spec,off,status", [("391.3@18.1", "", "ok"), ("391.3@18.1:0.1", "", "not_found"), ("391.3@18.2:0.3", "0.05", "ok")])
def test_wasm_rtref_route_and_cli_give_the_same_trace_and_evidence(work, spec, off, status):
    q = f"mz={ION}&tol={TOL}&level=1&rtref={spec}" + (f"&mzoff={off}" if off else "")
    got = wasm_route(work, "/api/xic", q)
    args = ["--mz-offset", off] if off else []
    doc = cli("trace", "xic", str(work / "scan.mzML"), "--da", TOL, "--mz", ION, "--rt-ref", spec, *args).stdout
    want = [m.groups() for m in re.finditer(r"\[([-0-9.e]+),([-0-9.e]+)\]", doc.split('"points":')[1].split(']]')[0] + ']')]
    assert list(zip(tokens(got, "rt"), tokens(got, "y"))) == want
    assert evidence(got) == evidence(doc)
    assert f'"status":"{status}"' in evidence(doc)
    mz, rest = spec.split("@")
    rt, span = (rest.split(":") + ["0.6"])[:2]
    only = wasm_route(work, "/api/rtref", f"mz={mz}&rt={rt}&span={span}&tol={TOL}&level=1&mzoff={off}")
    assert evidence(only) == evidence(doc)


def test_wasm_rtref_with_a_sweep_is_refused_by_its_key(work):
    plan = [{"op": "idxopen", "slot": 0, "name": "scan.mzML"}, {"op": "route", "slot": 0, "path": "/api/xic", "query": f"sweep=228:230:1&tol={TOL}&level=1&rtref=391.3@18.1"}]
    (work / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = json.loads(run("node", str(ROOT / "tests" / "rotte_wasm_node.js"), str(work / "pkg"), str(work / "scan.mzidx"), str(work / "scan.mzML"), str(work / "plan.json")).stdout)
    assert "err.rt.ref.spec" in json.dumps(out[1]), out[1]
