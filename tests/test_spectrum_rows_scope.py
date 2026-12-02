"""The MS² spectrum card has the same one-row header as the MS¹ card (fragments controls share the row, class .ms2c; fitHd moves the least important into «⋯» when narrow); the info rows (notes, retention times, CE, sample) are gone.
Static guard: no CSS, script or i18n key of those rows comes back, and no wrapped spectrum header comes back (the two-row MS² header of #3435 was removed on purpose). Real behaviour: e2e_spettro_righe."""
import re
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"
HEADER_SELECTOR = re.compile(r"\.pnl\.spec(?:\.ms2c)? \.hd\{flex-wrap:wrap|\.pnl\.spec(?:\.ms2c)? \.hd \.ctl\{display:flex;flex:1 1 100%")
ROW_REMNANTS = re.compile(r"\.srows|\.sr\b(?!-only)|\.sr-(?!only)|\.srl\b")
GONE_KEYS = ("srow.notes", "srow.rt", "srow.ce", "srow.sample")


def test_no_wrapped_spectrum_header():
    css = (WEB / "app.css").read_text(encoding="utf-8")
    assert not HEADER_SELECTOR.findall(css), "a wrapped spectrum header (two rows) is back"


def test_row_css_is_gone():
    css = (WEB / "app.css").read_text(encoding="utf-8")
    assert not ROW_REMNANTS.findall(css), f"CSS of the removed spectrum rows is back: {ROW_REMNANTS.findall(css)}"


def test_rows_script_builds_no_rows_and_is_gated_on_ms2():
    js = (WEB / "spettro-righe.js").read_text(encoding="utf-8")
    assert 'classList.toggle("ms2c"' in js and "p.level > 1" in js
    assert "srows" not in js and "createElement" not in js, "the rows script builds elements again"
    assert not any(k in js for k in GONE_KEYS)


def test_row_keys_are_gone_from_the_language_files():
    for f in (WEB / "lang").rglob("*"):
        if f.is_file() and f.suffix in (".js", ".json"):
            text = f.read_text(encoding="utf-8")
            for k in GONE_KEYS:
                assert f'"{k}' not in text, f"{k} still in {f.relative_to(WEB)}"
