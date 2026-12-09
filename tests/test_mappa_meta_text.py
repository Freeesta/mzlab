"""The metadata sheet of the map-points export states the unit-resolution XIC window with decimal points and through lang keys, never as a literal."""
import re
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"


def test_meta_window_text_has_decimal_points():
    lang = (WEB / "lang" / "en" / "maps.js").read_text(encoding="utf-8")
    m = re.search(r'"mappa\.meta\.xicLr": "([^"]*)"', lang)
    assert m and m.group(1) == "[n − 0.2; n + 0.8]"
    assert re.search(r'"mappa\.meta\.snapVal": "± 0\.2 min · ± 1 bin"', lang)


def test_table_source_has_no_bare_window_literal():
    src = (WEB / "mappa-tabella.js").read_text(encoding="utf-8")
    assert not re.search(r"\d,\d", "".join(re.findall(r'"[^"\n]*"', src)))     # a decimal comma inside a string literal
    assert 'T("mappa.meta.xicLr")' in src and 'T("mappa.meta.snapVal")' in src
