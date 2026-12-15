"""`specPick` of mzlab/web/eventi.js, run in node unchanged: inside the box of a precursor flag the XIC lens, the right-click menu and the ruler mean that
precursor at any x, before a peak label and the peak nearest along x (owner, 14 Dec)."""
import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"
SRC = (WEB / "eventi.js").read_text(encoding="utf-8")


def _pick(lbls, px, py):
    start = SRC.index("function specPick(")
    fn = SRC[start:SRC.index("\n}\n", start) + 3]
    a = "{ lbls: %s, snap: x => ({ m: 111.1 }) }" % json.dumps(lbls)
    js = fn + f"\nconsole.log(JSON.stringify(specPick({{ _a: {a} }}, {px}, {py})));"
    return json.loads(subprocess.run(["node", "-e", js], capture_output=True, text=True, check=True).stdout)


@pytest.mark.skipif(not shutil.which("node"), reason="node not installed")
def test_a_precursor_flag_wins_anywhere_inside_its_box():
    flag = {"fl": 3, "ion": 455.26, "x": 100, "y": 20, "w": 28, "h": 30}
    label = {"m": 453.33, "x": 104, "y": 40, "w": 40, "h": 12}
    for px, py in [(100, 20), (128, 50), (114, 35), (110, 45)]:
        assert _pick([label, flag], px, py) == 455.26, (px, py)
    assert _pick([label, flag], 140, 45) == 453.33                  # outside the flag box: the label under the pointer
    assert _pick([flag], 140, 45) == 111.1                           # no label: the snapped peak
    assert _pick([label], 110, 45) == 453.33


@pytest.mark.skipif(not shutil.which("node"), reason="node not installed")
def test_the_lens_and_the_menu_share_specpick():
    lens = (WEB / "xic-lente.js").read_text(encoding="utf-8")
    assert re.search(r"inBox \? specPick\(p, px, py\) : null", lens) and "flagIon" not in lens
