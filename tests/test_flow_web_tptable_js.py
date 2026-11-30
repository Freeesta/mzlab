"""tp.suspects in the page (flow/lazy/flow-web-tptable.js) through Node with a mock of the page: the hypotheses of the tp.generate step go to `flow_suspects` of interp with the parameters of the
instance merged over the defaults, the table is kept in OPFS under the key of the job and a second run finds it without asking the engine again, and an error of the engine reaches the page as its
key. The .wasm half is checked by tests/test_flowsuspects_wasm.py. Fails in CI without node."""
import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
pytestmark = pytest.mark.skipif(not shutil.which("node") and not os.environ.get("GITHUB_ACTIONS"), reason="node not available")


def page(answer):
    p = subprocess.run(["node", str(ROOT / "tests" / "flow_web_tptable_node.js"), str(ROOT), answer], capture_output=True, encoding="utf-8", cwd=ROOT)
    assert p.returncode == 0, p.stderr
    return json.loads(p.stdout)


def test_the_page_sends_the_hypotheses_to_the_engine_and_keeps_the_table():
    got = page("7,8,9")
    assert got["error"] is None
    (call,) = got["ident"]
    assert call == {"params": {"rt_win": 1, "rt": 4.5}, "hypotheses": "{HYP}"}
    (w,) = got["written"]
    assert w["bytes"] == [7, 8, 9] and w["path"].startswith("d/sha:spec\nsha:{HYP}") and w["path"].endswith(".mzfeat")
    assert got["files"]["sus"] == {"id": "sus", "name": "sus.mzfeat", "key": w["path"][2:-len(".mzfeat")]}
    assert got["first"] == ["started", "finished"]


def test_a_second_run_reads_the_kept_table_and_does_not_ask_again():
    got = page("7,8,9")
    assert len(got["ident"]) == 1 and len(got["written"]) == 1
    assert got["calls"] == ["cached"]


def test_an_error_of_the_engine_reaches_the_page_as_its_key():
    got = page("ERR" + json.dumps({"error_key": "err.suspects.param", "params": {"name": "rt"}}))
    assert got["error"]["key"] == "err.suspects.param" and got["error"]["params"] == {"name": "rt"}


def test_node_is_there_in_ci():
    assert shutil.which("node") or not os.environ.get("GITHUB_ACTIONS")
