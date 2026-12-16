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


def test_only_memory_mode_isolates_each_measurement():
    scenes = {"m/z": AXES, "RT": TRACE}
    standard, = probe.batches(scenes, False)
    assert standard == (None, scenes.items(), ("svg", "pdf"))
    groups = list(probe.batches(scenes, True))
    assert len(groups) == 8
    assert all(len(items) == len(formats) == 1 for _, items, formats in groups)
    assert {(size, items[0][0], formats[0]) for size, items, formats in groups} == {
        (size, label, fmt) for size in ((1440, 900), (820, 1180))
        for label in scenes for fmt in ("svg", "pdf")
    }


def test_measurement_surrounds_the_first_and_only_module_load():
    events, requests = [], []
    binding, wasm = probe.MODULE + ".js", probe.MODULE + "_bg.wasm"

    def measure():
        events.append("sample")
        return len(events)

    class Page:
        def evaluate(self, script, args):
            assert script == probe.ENCODE and args == ["pdf", "body"]
            events.append("encode")
            requests.extend([binding, wasm])
            return {"bytes": [1]}

    assert probe.encode(Page(), "pdf", "body", measure, requests) == (
        {"bytes": [1]}, {"renderer_hwm_kib": [1, 3]}
    )
    assert events == ["sample", "encode", "sample"]
    with pytest.raises(AssertionError):
        probe.encode(Page(), "pdf", "body", measure, requests)
    assert len(events) == 3


@pytest.mark.parametrize("suffixes", [[], [".js"], [".js", "_bg.wasm", "_bg.wasm"]])
def test_reject_incomplete_or_repeated_module_loads(suffixes):
    requests = []

    class Page:
        def evaluate(self, script, args):
            requests.extend(probe.MODULE + suffix for suffix in suffixes)
            return {}

    with pytest.raises(AssertionError):
        probe.encode(Page(), "svg", "body", lambda: 100, requests)
