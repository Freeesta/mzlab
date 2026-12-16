"""The shipped web fonts cannot yet cover all scientific PDF labels."""
import importlib.util
import hashlib
from pathlib import Path

import pytest

spec = importlib.util.spec_from_file_location(
    "font_probe", Path(__file__).resolve().parents[1] / "tools/figure_pdf_font_probe.py"
)
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)


def test_missing_distinguishes_micro_sign_from_mu_and_notdef():
    assert probe.missing({ord("μ"): "mu", ord("₂"): ".notdef"}, "μµ₂µ") == "µ₂"


def test_font_gate_requires_notice_metadata_and_allowed_flags():
    notice = "Copyright SIL Open Font License, Version 1.1"
    for flags in (0, 8):
        probe.check_embedding(flags, notice, notice)
    for flags in (2, 4, 256, 512, 264):
        with pytest.raises(ValueError):
            probe.check_embedding(flags, notice, notice)
    for left, right in (("", notice), (notice, "")):
        with pytest.raises(ValueError):
            probe.check_embedding(0, left, right)


def test_shipped_font_inventory():
    expected = {f"{name}-{weight}.woff2" for name in ("AtkinsonHyperlegibleNext", "OpenDyslexic")
                for weight in ("Regular", "Bold")}
    assert {p.name for p in probe.FONTS.glob("*.woff2")} == expected


def test_font_inputs_match_the_measured_versions():
    # Rerun the offline probe before accepting changed font files.
    measured = {
        "AtkinsonHyperlegibleNext-Bold.woff2": "dda449f0f556a595cffd0a9ce479bb1210beba286cb4c2f5aeca6975f9c85a3b",
        "AtkinsonHyperlegibleNext-Regular.woff2": "378aea0f5c1d179f4e0b5382c06bfc87571b98cfcc4fd1352bc979e2e2259c54",
        "OpenDyslexic-Bold.woff2": "b534a0b84ef3cca941ebdb506ce3f4e0010aa4ef881271bac8b6959dbf694fbf",
        "OpenDyslexic-Regular.woff2": "0441bc21071e42db57c217f93fbc48d3b55a2987c02814c94dc93621c42e8695",
    }
    for name, digest in measured.items():
        path = probe.FONTS / name
        assert hashlib.sha256(path.read_bytes()).hexdigest() == digest
        notice = path.with_name("OFL-" + path.stem.split("-")[0] + ".txt")
        assert "SIL Open Font License, Version 1.1" in notice.read_text(encoding="utf-8")


@pytest.mark.parametrize("box", [
    (-1, 0, 5, 5), (0, -1, 5, 5), (0, 0, 11, 5), (0, 0, 5, 21),
    (0, 0, 0, 5), (0, 1, 5, 1), (4, 0, 3, 1), (0, 0, float("nan"), 5),
])
def test_reject_clipped_or_empty_ink(box):
    probe.check_bounds((0, 0, 10, 20), 10, 20)
    with pytest.raises(ValueError, match="bounds"):
        probe.check_bounds(box, 10, 20)


@pytest.mark.parametrize("changed", [(b"other", b"pdf"), (b"font", b"other")])
def test_probe_rejects_byte_drift_in_either_output(monkeypatch, changed):
    builds = iter([({}, "μ", b"font", b"pdf"), ({}, "μ", *changed)])
    monkeypatch.setattr(probe, "build", lambda path: next(builds))
    with pytest.raises(ValueError, match="Non-deterministic"):
        probe.measure(Path("fixture.woff2"))


def test_probe_reports_both_hashes_after_matching_builds(monkeypatch):
    calls = []

    def build(path):
        calls.append(path)
        return {}, "μµ", b"subset", b"document"

    monkeypatch.setattr(probe, "build", build)
    monkeypatch.setattr(probe.subprocess, "check_output", lambda *args, **kw: "μµ\n".encode())
    monkeypatch.setattr(probe, "inspect_text", lambda blob, text: {"ink_pt": [1, 2, 3, 4]})
    path = Path("fixture.woff2")
    row = probe.measure(path)
    assert calls == [path, path]
    assert row["ink_pt"] == [1, 2, 3, 4]
    assert row["subset_sha256"] == hashlib.sha256(b"subset").hexdigest()
    assert row["pdf_sha256"] == hashlib.sha256(b"document").hexdigest()


def test_dejavu_rejects_unreviewed_binary_before_decoding(tmp_path):
    path = tmp_path / "DejaVuSans.ttf"
    path.write_bytes(b"unreviewed")
    with pytest.raises(ValueError, match="Unexpected local DejaVu"):
        probe.measure(path, dejavu=True)


def test_dejavu_terms_are_separate_from_the_bundled_ofl_check(monkeypatch):
    terms = "Bitstream Vera and Arev fixture"
    monkeypatch.setattr(probe, "DEJAVU_TERMS_SHA256", hashlib.sha256(terms.encode()).hexdigest())
    probe.check_dejavu(0, terms)
    for flags, text in [(0, ""), (0, "SIL Open Font License, Version 1.1"),
                        (0, terms + " changed"), (8, terms), (256, terms)]:
        with pytest.raises(ValueError, match="Bitstream Vera and Arev"):
            probe.check_dejavu(flags, text)
    with pytest.raises(ValueError):
        probe.check_embedding(0, "Copyright " + terms, terms)


def test_fallback_fixture_includes_all_scientific_signs_and_distinct_micro_symbols():
    assert set("₊₋⁺⁻μµ") <= set(probe.TARGET)
    cmap = {ord(char): "glyph" for char in probe.TARGET}
    assert not probe.missing(cmap, probe.TARGET)
    del cmap[ord("⁻")]
    assert probe.missing(cmap, probe.TARGET) == "⁻"
