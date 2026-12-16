"""The shipped web fonts cannot yet cover all scientific PDF labels."""
import importlib.util
import shutil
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


def test_optional_embedded_subset_and_poppler_round_trip():
    pytest.importorskip("fontTools")
    pytest.importorskip("pymupdf")
    if not (importlib.util.find_spec("brotli") or importlib.util.find_spec("brotlicffi")):
        pytest.skip("Optional Brotli decoder unavailable")
    if not shutil.which("pdftotext"):
        pytest.skip("Optional Poppler extractor unavailable")
    for path in sorted(probe.FONTS.glob("*.woff2")):
        row = probe.measure(path)
        assert 0 < row["subset"] < row["sfnt"]
        assert row["pdf"] > 0
        assert set("₊₋⁺⁻") <= set(row["missing"])
        if path.name.startswith("Atkinson"):
            assert row["fsType"] == 0 and row["extracted"] == probe.COMMON
            assert set("µ₂→") <= set(row["missing"])
        else:
            assert row["fsType"] == 8 and row["extracted"] == probe.COMMON + " " + probe.CHEM
            assert row["missing"] == "₊₋⁺⁻"
