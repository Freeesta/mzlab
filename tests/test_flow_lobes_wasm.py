"""The side lobes an alignment drops, in the record of the page and of `mzlab-cli flow run`: three Orbitrap-like files (`FTMS`) with a weak co-eluter 100 ppm
from an ion 100 times taller. The page's record (`flow_job_meta` of the feature .wasm per job, spread into its report, then `record_prov` of the rotte .wasm,
through Node) is the `prov.json` of `flow run` byte for byte apart from what only the CLI writes and the times, and both name the rows dropped per file
(`side_lobes_dropped` of the `file` of `features.align` and `features.gapfill`). Invented values. Skipped without cargo, wasm-bindgen or node on a local
machine, never in CI."""
import json
import sys
from pathlib import Path

import numpy as np
from cargo_util import cli, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
ROOTS = ["s_t000", "s_t010", "s_t030"]
TALL = 300.1234
WEAK = TALL * (1 + 100e-6)


def series(path: Path, k: int):
    """80 FTMS scans: the tall ion and its weak co-eluter with the same apex, a second ion alone and a flat one."""
    from dati_sintetici import _spec, _write
    specs = []
    for i in range(80):
        rt = 1.0 + 0.02 * i
        c = 1.8 + 0.01 * k
        g = lambda x: np.exp(-0.5 * ((rt - x) / 0.08) ** 2)  # noqa: E731
        mz = np.array([150.0, TALL, WEAK, 512.2468])
        it = np.maximum([50.0, 2e8 * g(c), 2e6 * g(c), 5e6 * g(c + 0.3)], 50.0)
        specs.append(_spec(i, rt, mz, it, filt="FTMS + c ESI Full ms [100.0000-1000.0000]"))
    _write(path, specs, [])


def plan():
    src = ["file:" + r + ".mzML" for r in ROOTS]
    return {"format": "mzflow/2", "inputs": [{"name": r + ".mzML", "type": "raw"} for r in ROOTS],
            "steps": [{"id": "idx", "step": "index.mzidx@1", "in": {"source": src}},
                      {"id": "det", "step": "features.detect@1", "in": {"index": ["idx.index"]}},
                      {"id": "ali", "step": "features.align@1", "in": {"peaks": ["det.peaks"]}},
                      {"id": "gap", "step": "features.gapfill@1", "in": {"table": "ali.table", "index": ["idx.index"]}}]}


def untimed(doc):
    """The record without what only the CLI writes (modules, commit, citation) and the fields that change from run to run."""
    for key in ("modules", "commit", "citation", "agent", "started", "finished"):
        doc.pop(key, None)
    for a in doc["activity"].values():
        for key in ("ms", "heap_peak_bytes"):
            a.pop(key, None)
    return doc


def test_the_page_and_flow_run_name_the_side_lobes_dropped_per_file(tmp_path):
    data = tmp_path / "data"
    data.mkdir()
    for k, r in enumerate(ROOTS):
        series(data / (r + ".mzML"), k)
    (tmp_path / "plan.json").write_text(json.dumps(plan()), encoding="utf-8")
    out = tmp_path / "out"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(data), "--out", str(out))
    (tmp_path / "registry.json").write_text(cli("flow", "steps", "--json").stdout, encoding="utf-8")
    feat, rotte = tmp_path / "feat", tmp_path / "rotte"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(feat), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm")))
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(rotte), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-rotte-wasm")))
    native = json.loads((out / "prov.json").read_text(encoding="utf-8"))
    page = json.loads(run("node", str(ROOT / "tests" / "flow_lobes_node.js"), str(feat), str(rotte), str(out / "plan.json"), str(tmp_path / "registry.json"),
                          str(out), *ROOTS).stdout)
    for doc in (native, page):
        for inst in ("ali", "gap"):
            assert doc["activity"][inst]["files"][""] == {"side_lobes_dropped": [1, 1, 1]}
    assert json.dumps(untimed(page)["activity"]) == json.dumps(untimed(native)["activity"])
