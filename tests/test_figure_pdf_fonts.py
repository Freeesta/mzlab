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
