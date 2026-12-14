"""The smoothed trace is drawn as a plain line: its up/down flips never exceed those of the raw line (no steps or teeth from per-column strokes)."""
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def test_smoothed_line_is_not_more_jagged_than_raw():
    assert shutil.which("node"), "node is required for this test"
    r = subprocess.run(["node", str(ROOT / "tests" / "smooth_line_node.mjs")], capture_output=True, text=True, check=False)
    assert r.returncode == 0, r.stderr[-2000:]
    *rows, dip = json.loads(r.stdout)
    assert dip["dip"] >= 100, dip          # the dip of -500 is drawn (pixel y 50 + 50 = 100), not flattened to zero
    assert dip["logPeak"] <= 48, dip       # log scale: the +20 peak (pixel y 48) is kept, not the clamped -200 dip
    for o in rows:
        assert o["smooth"] <= o["raw"], o
        assert o["monotoneX"] is True, o
        assert o["pts"] <= 2 * o["cols"] * 1.5 + 4, o          # at most ~1.5 vertices per pixel column
