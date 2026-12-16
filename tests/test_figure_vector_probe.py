"""Check fixture and geometry validators without the optional browser toolchain."""
import importlib.util
from pathlib import Path

import pytest

spec = importlib.util.spec_from_file_location(
    "vector_probe", Path(__file__).resolve().parents[1] / "tools/figure_vector_browser_probe.py"
)
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)

AXES = [(40, 50), (40, 290), (685, 290)]
TRACE = [(40, 290), (130, 308), (315, 70), (660, 290)]
SCENE = probe.request("RT 3.125 min", [AXES, TRACE], 720, 360, 300, "#0072b2")
SVG = b"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 720 360">
<metadata/><polyline points="40,50 40,290 685,290"/><polyline points="40,290 130,308 315,70 660,290"/>
<text x="40" y="30">RT 3.125 min</text></svg>"""


def test_scene_keeps_negative_excursion_and_axes_separate():
    axes, trace, text = SCENE["scene"]["primitives"]
    assert axes["Polyline"]["points"] == AXES
    assert trace["Polyline"] == {"width": 2, "color": [0, 114, 178], "points": TRACE}
    assert text["Label"]["text"] == "RT 3.125 min"
    probe.check_svg(SVG, SCENE)


@pytest.mark.parametrize("before,after", [
    (b"130,308", b"130,290"),
    (b"RT 3.125", b"RT 3.12"),
    (b"685,290", b"685,291"),
    (b"<metadata/>", b"<metadata/><image/>"),
])
def test_svg_drift_and_raster_rejected(before, after):
    with pytest.raises(AssertionError):
        probe.check_svg(SVG.replace(before, after), SCENE)


def test_pdf_checks_physical_size_and_path_direction(monkeypatch):
    monkeypatch.setattr(probe.subprocess, "check_output", lambda *args, **kwargs: b"RT 3.125 min")
    pdf = (b"/MediaBox [0 0 172.800000 86.400000]\n40 50 m\n40 290 l\n685 290 l\n"
           b"40 290 m\n130 308 l\n315 70 l\n660 290 l\n")
    probe.check_pdf(pdf, SCENE)
    for bad in [pdf.replace(b"172.8", b"172.9"), pdf.replace(b"40 290 m", b"40 290 l"), pdf + b"/Subtype /Image"]:
        with pytest.raises(AssertionError):
            probe.check_pdf(bad, SCENE)
