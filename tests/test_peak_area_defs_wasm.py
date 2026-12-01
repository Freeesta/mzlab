"""The named areas and S/N of `peak auto-lr` and `peak table` in the site: the engine .wasm (`lr_auto_integrate`, through Node) writes byte for byte the JSON of `mzlab-cli peak auto-lr`
(`area_signed`, `definitions`), and the lazy `rotte` .wasm (`manual_table`) writes byte for byte the CSV of `mzlab-cli peak table --columns state,engine` (`area_pos`, `sn_engine`, the `flag`
column and the forced word of a negative area; the `--json` form adds `definitions` in the CLI only, which has no page counterpart). Synthetic trace. Skipped on a machine without cargo,
wasm-bindgen or node; in CI a missing tool fails."""
import json
import math
import os
import shutil
from pathlib import Path

import pytest
from cargo_util import build, cli, run, wasm_module

TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
# skipped on a machine without the tools, but never silently in CI: there it must run
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")

NODE = """const [dir, rotte, mode, a, b] = process.argv.slice(2);
const fs = require('fs'), t = p => fs.readFileSync(p, 'utf8');
if (mode === 'auto') {
  const w = require(dir + '/mzlab_wasm.js'), d = JSON.parse(t(a));
  process.stdout.write(w.lr_auto_integrate(new Float64Array(d.rt), new Float64Array(d.y), d.rt[0], d.rt[d.rt.length - 1], new Float64Array(0)));
} else {
  process.stdout.write(require(rotte + '/mzlab_rotte_wasm.js').manual_table(t(a), t(b), false));
}"""


def trace():
    rt = [round(1.0 + i * 0.01, 2) for i in range(600)]
    y = []
    for i, x in enumerate(rt):
        g = lambda c, h, w: h * 2.718281828459045 ** (-(((x - c) / w) ** 2) / 2)
        wave = 6.0 * math.sin(i * 0.9) + 4.0 * math.cos(i * 2.3)
        y.append(round(100.0 + 0.8 * (x - 1.0) + wave + g(3.0, 4000.0, 0.06) + g(5.0, 900.0, 0.08), 3))
    return rt, y


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    w = tmp_path_factory.mktemp("areadefs")
    rt, y = trace()
    (w / "t.json").write_text(json.dumps({"rt": rt, "y": y}), encoding="utf-8")
    (w / "t.csv").write_text("".join(f"{a},{b}\n" for a, b in zip(rt, y)), encoding="utf-8")
    (w / "files.json").write_text(json.dumps([{"name": "a.mzML", "transitions": [{"q1": 100.1, "rt": rt, "y": y}]}]), encoding="utf-8")
    # a window of the engine (origin auto, its sn), one you drew, and one whose line sits above the trace: negative area
    wins = [{"file": 0, "tr": 0, "a": 2.8, "b": 3.2, "baseline": "line", "line": [2.8, 100, 3.2, 100], "origin": "auto", "sn": 123.4},
            {"file": 0, "tr": 0, "a": 4.8, "b": 5.2},
            {"file": 0, "tr": 0, "a": 6.0, "b": 6.5, "baseline": "line", "line": [6.0, 400, 6.5, 400]}]
    (w / "windows.json").write_text(json.dumps({"windows": wins, "columns": ["state", "engine"]}), encoding="utf-8")
    build("-p", "mzlab-cli")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(w / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(w / "rotte"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-rotte-wasm")))
    (w / "run.js").write_text(NODE, encoding="utf-8")
    return w


def node(work, mode, a, b=""):
    return run("node", str(work / "run.js"), str(work / "pkg"), str(work / "rotte"), mode, str(work / a), str(work / b) if b else "").stdout


def test_the_wasm_auto_lr_is_the_cli_json_byte_for_byte(work):
    app = cli("peak", "auto-lr", str(work / "t.csv")).stdout
    site = node(work, "auto", "t.json")
    assert site.strip() == app.strip()
    doc = json.loads(app)
    assert doc["peaks"] and all("area_signed" in p for p in doc["peaks"]) and "area_signed" in doc["definitions"]


def test_the_wasm_table_is_the_cli_table_byte_for_byte_with_engine_and_flag(work):
    app = cli("peak", "table", "--traces", str(work / "files.json"), "--windows", str(work / "windows.json")).stdout
    site = node(work, "table", "files.json", "windows.json")
    assert site == app
    head, *rows = [r.split(",") for r in app.splitlines()]
    col = {h: i for i, h in enumerate(head)}
    assert head[-4:] == ["state", "flag", "area_pos", "sn_engine"]
    assert [r[col["sn_engine"]] for r in rows] == ["123.40", "", ""]
    assert [(r[col["state"]], r[col["flag"]]) for r in rows] == [("detected", ""), ("forced", ""), ("forced", "negative_area")]
