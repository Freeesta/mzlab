"""`flagIon` of mzlab/web/xic-lente.js, run in node unchanged: inside the box of a precursor flag the XIC lens means that precursor at any x,
before a peak label and the peak nearest along x (owner, 14 Dec)."""
import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest

SRC = (Path(__file__).resolve().parent.parent / "mzlab" / "web" / "xic-lente.js").read_text(encoding="utf-8")


def _ion(lbls, px, py):
    fn = re.search(r"^\s*const flagIon = .*$", SRC, re.M).group(0)
    js = fn + f"\nconsole.log(JSON.stringify(flagIon({{ _a: {{ lbls: {json.dumps(lbls)} }} }}, {px}, {py})));"
    return json.loads(subprocess.run(["node", "-e", js], capture_output=True, text=True, check=True).stdout)


@pytest.mark.skipif(not shutil.which("node"), reason="node not installed")
def test_a_precursor_flag_wins_anywhere_inside_its_box():
    flag = {"fl": 3, "ion": 455.26, "x": 100, "y": 20, "w": 28, "h": 30}
    label = {"m": 453.33, "x": 104, "y": 40, "w": 40, "h": 12}
    for px, py in [(100, 20), (128, 50), (114, 35), (110, 45)]:
        assert _ion([label, flag], px, py) == 455.26, (px, py)
    assert _ion([label, flag], 140, 45) is None                     # outside the flag box: the label and the snapped peak decide (specPick)
    assert _ion([label], 110, 45) is None


@pytest.mark.skipif(not shutil.which("node"), reason="node not installed")
def test_the_lens_asks_the_flag_first():
    assert re.search(r"flagIon\(p, px, py\) \?\? specPick\(p, px, py\)", SRC)
