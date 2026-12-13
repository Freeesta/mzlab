"""The sight sticks to real data (mirino.js): the nearest scan by RT and the most intense peak near the pointer m/z."""
import json
import shutil
import subprocess
from pathlib import Path

import pytest

JS = Path(__file__).resolve().parents[1] / "mzlab" / "web" / "mirino.js"
needs_node = pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")


def run(expr):
    code = f"const o=require({str(JS)!r});console.log(JSON.stringify({expr}))"
    return json.loads(subprocess.run(["node", "-e", code], check=True, capture_output=True, encoding="utf-8").stdout)


@needs_node
def test_aim_takes_the_most_intense_peak_in_the_window():
    assert run("o.aim([291.10, 291.51, 291.52, 292.0],[5, 40, 90, 500], 291.5148, 0.02)") == 2


@needs_node
def test_aim_is_minus_one_when_nothing_is_near():
    assert run("o.aim([100.0, 300.0],[5, 9], 291.5148, 0.02)") == -1
    assert run("o.aim([], [], 291.5, 1)") == -1


@needs_node
def test_aim_ignores_empty_peaks_and_keeps_the_first_on_a_tie():
    assert run("o.aim([291.50, 291.51],[0, 0], 291.505, 0.1)") == -1
    assert run("o.aim([291.50, 291.51],[7, 7], 291.505, 0.1)") == 0


@needs_node
def test_nearest_scan_for_a_pointer_between_ms1_scans():
    assert run("o.nearest([0.0, 0.5, 1.0, 1.5], 0.74)") == 1
    assert run("o.nearest([0.0, 0.5, 1.0, 1.5], 99)") == 3


@needs_node
def test_aim_at_moves_the_pointer_or_marks_none():
    r = run("o.aimAt({mz:[291.51,291.52],y:[40,90]},{rt:1,mz:291.5148},0.02)")
    assert r == {"rt": 1, "mz": 291.52, "aimed": 291.5148}
    assert run("o.aimAt({mz:[100],y:[9]},{rt:1,mz:291.5},0.02)") == {"rt": 1, "mz": 291.5, "none": True}


@needs_node
def test_aim_at_keeps_the_trace_on_screen_while_the_peak_is_inside_it():
    prev = "{c:291.5200,tol:0.01}"
    assert run(f"o.aimAt({{mz:[291.5203],y:[9]}},{{rt:1,mz:291.51}},0.02,{prev})")["mz"] == 291.52
    assert run(f"o.aimAt({{mz:[291.5290],y:[9]}},{{rt:1,mz:291.51}},0.02,{prev})")["mz"] == 291.529
    assert run("o.aimAt({mz:[291.5203],y:[9]},{rt:1,mz:291.51},0.02,null)")["mz"] == 291.5203


@needs_node
def test_only_the_last_uncached_scan_asks_for_a_trace_during_a_sweep():
    code = f"const o=require({str(JS)!r});" + """
    (async () => {
      const traces = [];
      let pt = {rt: 0, mz: 20};
      for (let i = 0; i < 70; i++) {
        const requested = pt;
        const frame = done => {
          if (i < 69) pt = {rt: i + 1, mz: 20 + i % 7};
          done();
        };
        if (await o.stillAimed(requested, () => pt, frame)) traces.push(requested.rt);
      }
      const hit = await o.stillAimed(pt, () => ({...pt}), null);
      const left = await o.stillAimed(pt, () => null, null);
      const moved = await o.stillAimed(pt, () => ({...pt, mz: 99}), null);
      console.log(JSON.stringify([traces, hit, left, moved]));
    })();
    """
    result = subprocess.run(["node", "-e", code], check=True, capture_output=True, encoding="utf-8")
    assert json.loads(result.stdout) == [[69], True, False, False]
