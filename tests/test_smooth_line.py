"""The smoothed trace is drawn as a plain line: its up/down flips never exceed those of the raw line (no steps or teeth from per-column strokes)."""
import json
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent


@pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")
def test_smoothed_line_is_not_more_jagged_than_raw():
    r = subprocess.run(["node", str(ROOT / "tests" / "smooth_line_node.mjs")], capture_output=True, text=True, check=False)
    assert r.returncode == 0, r.stderr[-2000:]
    for o in json.loads(r.stdout):
        assert o["smooth"] <= o["raw"], o
        assert o["monotoneX"] is True, o
        assert o["pts"] <= 2 * o["cols"] * 1.5 + 4, o          # at most ~1.5 vertices per pixel column
