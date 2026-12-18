"""`kinetic-class/1`, the output of the Flow step `table.kinetic_class@1`, is served by `mzlab-cli schema` and the real output of a `flow run` on the synthetic unit-resolution files of
`tools/lr_synthetic.py` (T0, a blank and one treated file with a time) respects it. The byte parity with the `.wasm` is `test_kinetic_class_wasm.py`."""
import json
import sys

import pytest
from jsonschema import Draft202012Validator

from cargo_util import ROOT, cli

sys.path.insert(0, str(ROOT / "tools"))

NAMES = ["LR_bench-noise-s1.mzML", "LR_bench-blank-s1.mzML", "LR_bench-s1.mzML"]


def schema():
    return json.loads((ROOT / "docs/schemi/kinetic-class-1.json").read_text(encoding="utf-8"))


def test_the_schema_is_valid_and_served():
    s = schema()
    Draft202012Validator.check_schema(s)
    assert s["$id"] == "kinetic-class/1"
    assert json.loads(cli("schema", "kinetic-class/1").stdout) == s
    assert "kinetic-class/1" in {x["name"] for x in json.loads(cli("schema", "--list").stdout)["schemas"]}


def test_the_output_of_the_step_respects_the_schema(tmp_path):
    pytest.importorskip("numpy")
    import lr_synthetic
    lr_synthetic.make(tmp_path, 1)
    out = cli("sample", "table", *[str(tmp_path / n) for n in NAMES]).stdout
    doc = json.loads(out[out.index("{"):])
    doc["samples"][0].update(kind="t0", time=0.0, time_min=0.0)
    doc["samples"][2].update(series="A", time=10.0, time_min=10.0)
    (tmp_path / "samples.json").write_text(json.dumps(doc), encoding="utf-8")
    plan = {"format": "mzflow/2", "inputs": [{"name": n, "type": "raw"} for n in NAMES] + [{"name": "samples.json", "type": "samples"}],
            "steps": [{"id": "idx", "step": "index.mzidx@1", "in": {"source": ["file:" + n for n in NAMES]}},
                      {"id": "det", "step": "features.detect@1", "in": {"index": ["idx.index"]}},
                      {"id": "ali", "step": "features.align@1", "in": {"peaks": ["det.peaks"]}},
                      {"id": "gap", "step": "features.gapfill@1", "in": {"table": "ali.table", "index": ["idx.index"]}},
                      {"id": "kc", "step": "table.kinetic_class@1", "in": {"table": "gap.table", "samples": "file:samples.json"}}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(tmp_path), "--out", str(tmp_path / "run"))
    got = json.loads((tmp_path / "run" / "kc.json").read_text(encoding="utf-8"))
    errors = [f"{list(e.path)}: {e.message}" for e in Draft202012Validator(schema()).iter_errors(got)]
    assert not errors, errors[:5]
    assert got["rows"] and sum(got["counts"].values()) == len(got["rows"])
    # the treated file has a time: it is a treated column, not a file left out, and the series has points
    cond = got["conditions"][0]
    assert cond["treated"] and not cond["ignored_no_time"], cond
    assert 10.0 in cond["times"], cond
