"""Every setting the search box can change has its keyword line and its names in the language files, so a new setting without words fails here."""
import re
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"


def test_every_found_setting_has_words_and_names():
    js = (WEB / "ricerca-impostazioni.js").read_text(encoding="utf-8")
    ids = re.findall(r'\{ id: "(\w+)", name: "([\w.]+)"', js)
    assert len(ids) >= 8, ids
    lang = "".join(p.read_text(encoding="utf-8") for p in (WEB / "lang" / "en").glob("*.js"))
    for sid, name in ids:
        assert f'"pal.set.kw.{sid}"' in lang, f"setting {sid} has no keyword line"
        assert f'"{name}"' in lang, f"setting {sid}: name key {name} is missing"
    for v in re.findall(r'"(settings\.[\w.]+)"\]', js):
        assert f'"{v}"' in lang, v
