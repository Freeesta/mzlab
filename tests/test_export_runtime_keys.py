"""The run-state keys the data export leaves out (esporta-dati.js RUNTIME) are the names the page really writes."""
import re
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"


def runtime():
    m = re.search(r"export const RUNTIME = /(.+)/;", (WEB / "esporta-dati.js").read_text(encoding="utf-8"))
    return re.compile(m.group(1))


def test_runtime_keys_are_the_written_ones():
    rx = runtime()
    for k in ("mzlab.launches", "mzlab.migrated", "mzlab.session", "mzlab.session.row", "qqq.run"):
        assert rx.match(k), k
    # the old Italian names are gone
    for k in ("mzlab.avvii", "mzlab.migrato", "mzlab.sessione"):
        assert not rx.match(k), k


def test_the_written_names_exist_in_the_page_code():
    src = (WEB / "nomi.js").read_text(encoding="utf-8")
    assert '"mzlab.launches"' in src and '"mzlab.migrated"' in src
    assert 'KEY("session")' in (WEB / "avvio-progressivo.js").read_text(encoding="utf-8")
