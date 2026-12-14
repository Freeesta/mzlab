"""Default XIC window at unit resolution: the unit cell [n - 0.2, n + 0.8] of the spectrum peaks that holds the m/z, clicked or typed alike.
The rule is `xicWin` of mzlab/web/pannelli.js (with its rounding `rh`); this runs those lines in node, unchanged, against `peaks.py`."""
import json
import re
import shutil
import subprocess
from pathlib import Path

import numpy as np
import pytest

from mzlab.peaks import XIC_BELOW, merge_unit, nominal

SRC = (Path(__file__).resolve().parent.parent / "mzlab" / "web" / "pannelli.js").read_text(encoding="utf-8")
NODE = pytest.mark.skipif(not shutil.which("node"), reason="node not installed")


def _windows(values):
    lines = [re.search(rf"^const {n} = .*$", SRC, re.M).group(0) for n in ("rh", "XIC_BELOW", "xicWin")]
    js = "\n".join(lines) + f"\nconsole.log(JSON.stringify({json.dumps(values)}.map(([v, o]) => xicWin(v, o))));"
    return json.loads(subprocess.run(["node", "-e", js], capture_output=True, text=True, check=True).stdout)


@NODE
def test_unit_window_is_the_cell_of_the_peak():
    cases = {(264, False): [263.8, 264.8], (364.3, True): [363.8, 364.8], (364.37, True): [363.8, 364.8], (364.6, False): [363.8, 364.8],
             (364.8, False): [364.8, 365.8], (364.79, True): [363.8, 364.8], (100.26, False): [99.8, 100.8], (46.07, False): [45.8, 46.8]}
    got = _windows([list(k) for k in cases])
    assert got == list(cases.values()), got


@NODE
def test_window_matches_the_nominal_mass_of_the_spectrum():
    vals = [194.04, 299.9, 363.7, 385.3, 1000.5, 195.8, 263.8, 196.79]
    got = _windows([[v, True] for v in vals])
    assert got == [[round(n - XIC_BELOW, 1), round(n + 1 - XIC_BELOW, 1)] for n in nominal(vals).tolist()], got


@NODE
def test_clicked_and_typed_give_the_same_window():
    vals = [194.04, 299.9, 363.7, 385.3, 1000.5]
    assert _windows([[v, True] for v in vals]) == _windows([[v, False] for v in vals])


@NODE
def test_xic_of_a_clicked_peak_keeps_every_scan():
    """An instrument about +0.3 Da off: the centroid of nominal 254 moves between 254.24 and 254.33 from scan to scan (invented values). The spectrum
    merges each one into the peak 254, so clicking that peak must give an XIC with no false zero; the old window [253.8, 254.3] lost every centroid above 254.3."""
    rng = np.random.default_rng(7)
    cents = 254.0 + rng.uniform(0.24, 0.33, 400)
    heights = rng.uniform(1e5, 1e6, cents.size)
    pm, _ = merge_unit(cents, heights)
    assert pm.size == 1
    (a, b), = _windows([[float(pm[0]), True]])
    inside = (cents >= a) & (cents <= b)
    assert inside.all(), f"{(~inside).sum()} of {cents.size} scans fall outside {a}-{b}"
