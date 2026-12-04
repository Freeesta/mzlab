"""features.union per polarity (F.splitPolarity of flow/lazy/flow-plan.js) through Node: the twin node reads the same tables, keeps the other parameters and takes the other polarity.
Fails in CI without node."""
import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
pytestmark = pytest.mark.skipif(not shutil.which("node") and not os.environ.get("GITHUB_ACTIONS"), reason="node not available")
TABLES = {"table": ["a.table", "b.table"]}


def split(step):
    plan = {"inputs": [], "steps": [step, {"id": "idx", "step": "index.mzidx@1", "in": {}}]}
    p = subprocess.run(["node", str(ROOT / "tests" / "flow_split_polarity_node.js"), str(ROOT), json.dumps(plan)], capture_output=True, encoding="utf-8", cwd=ROOT)
    assert p.returncode == 0, p.stderr
    return json.loads(p.stdout)


def test_an_any_node_becomes_the_positive_one_and_gets_a_negative_twin():
    got = split({"id": "union", "step": "features.union@1", "in": TABLES, "params": {"da": 0.3}})
    assert got["ids"] == ["union2"]
    a, b = got["steps"][:2]
    assert (a["params"], b["params"]) == ({"da": 0.3, "polarity": "+"}, {"da": 0.3, "polarity": "-"}) and b["id"] == "union2"
    assert a["in"] == b["in"] == TABLES


def test_a_negative_node_gets_a_positive_twin_after_it():
    got = split({"id": "union", "step": "features.union@1", "in": TABLES, "params": {"polarity": "-"}})
    assert [s["params"]["polarity"] for s in got["steps"][:2]] == ["-", "+"]


def test_a_node_that_is_no_union_is_left_alone():
    got = split({"id": "x", "step": "features.align@1", "in": {}})
    assert got["ids"] == [] and len(got["steps"]) == 2


def test_node_is_there_in_ci():
    assert shutil.which("node") or not os.environ.get("GITHUB_ACTIONS")
