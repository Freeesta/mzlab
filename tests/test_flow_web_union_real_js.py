"""The real answer of the `lr_union` op in the page: flow-web-union.js runs over the `lr_union` case cut out of rust-worker.js and the real flowtab and rotte .wasm (through Node), so the shape
of the answer (`{info: <union/1 text>}`, no other key) and the two kept files are the bytes of the committed golden of the engine test (crates/mzlab-feat/tests/data/union). A bad value reaches the
page as its key. Fails in CI without cargo, wasm-bindgen or node (tests/test_flowtab_union_wasm.py has the same legs)."""
import json
from pathlib import Path

import pytest
from cargo_util import run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "union"
DEFAULTS = {"da": 0.5, "rt_tol": 0.1, "rt_warp": "off", "rt_gap": 0.5, "min_series": 1, "pad": 0, "polarity": "any", "origin": "off", "states": ""}

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("union_real")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_tab")))
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "rotte"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-rotte-wasm")))
    return d


def page(pkg, params):
    out = run("node", str(ROOT / "tests" / "flow_web_union_real_node.js"), str(ROOT), str(pkg / "pkg"), str(pkg / "rotte"), json.dumps({**DEFAULTS, **params}), str(DATA / "a.mzfeat"), str(DATA / "b.mzfeat")).stdout
    return json.loads(out)


def test_the_worker_answer_is_only_the_info_text_and_the_page_keeps_the_golden_bytes(pkg):
    got = page(pkg, {})
    assert got["error"] is None
    assert got["answerKeys"] == ["info"] and got["infoType"] == "string"
    assert got["files"]["u"] == {"id": "u", "name": "u.csv", "text": (DATA / "union.csv").read_text(encoding="utf-8")}
    assert got["files"]["u.union"] == {"id": "u", "name": "u.union.json", "text": (DATA / "union.json").read_text(encoding="utf-8")}
    assert got["calls"] == ["started", "finished"] and len(got["remembered"]) == 2


def test_a_bad_value_reaches_the_page_as_the_key_of_the_engine(pkg):
    got = page(pkg, {"da": 9})
    assert got["error"]["key"] == "err.union.param"
    assert got["files"] == {}
