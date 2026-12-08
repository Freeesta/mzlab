"""Default file palette: colour-blind separation and contrast (see docs studio colours).

Distances are OKLab x100 between every pair, plain and with protanopia and
deuteranopia simulated (Machado 2009, severity 1).
"""
import itertools
import re
from pathlib import Path

SRC = Path(__file__).resolve().parents[1] / "mzlab/web/explore.js"
MACHADO = {
    "prot": [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    "deut": [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
}


def _block():
    m = re.search(r"PALS\.file = \{(.*?)\};", SRC.read_text(), re.S)
    assert m, "PALS.file block not found"
    cat = re.search(r"\bcat: \[(.*?)\]", m.group(1), re.S).group(1)
    dark = re.search(r"catDark: \[(.*?)\]", m.group(1), re.S).group(1)
    return re.findall(r"#[0-9a-f]{6}", cat), re.findall(r"#[0-9a-f]{6}", dark)


def _lin(h):
    c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]


def _oklab(rgb):
    r, g, b = rgb
    l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b) ** (1 / 3)
    m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b) ** (1 / 3)
    s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b) ** (1 / 3)
    return [0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s]


def _sim(rgb, mat):
    return [min(1, max(0, sum(mat[i][j] * rgb[j] for j in range(3)))) for i in range(3)]


def _min_dist(cols, mat=None):
    labs = [_oklab(_sim(_lin(c), mat) if mat else _lin(c)) for c in cols]
    return min(100 * sum((a - b) ** 2 for a, b in zip(x, y)) ** 0.5 for x, y in itertools.combinations(labs, 2))


def _lum(h):
    r, g, b = _lin(h)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def _contrast(h, bg):
    a, b = sorted((_lum(h), _lum(bg)), reverse=True)
    return (a + 0.05) / (b + 0.05)


def test_eight_colours_each():
    light, dark = _block()
    assert len(light) == 8 and len(dark) == 8


def test_light_separated_for_cvd_and_normal():
    light, _ = _block()
    assert _min_dist(light) >= 15
    for mat in MACHADO.values():
        assert _min_dist(light, mat) >= 8


def test_dark_separated_for_cvd_and_normal():
    _, dark = _block()
    assert _min_dist(dark) >= 12  # dark set is still to be refined (study: 12.7)
    for mat in MACHADO.values():
        assert _min_dist(dark, mat) >= 6


def test_line_contrast():
    light, dark = _block()
    assert all(_contrast(c, "#ffffff") >= 3 for c in light)
    assert all(_contrast(c, "#000000") >= 3 for c in dark)
