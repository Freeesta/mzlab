"""The notice that stays at the old address after the move to mzCommons (tools/moved_stub, docs/agenti/org-move.md)."""
from pathlib import Path

STUB = Path(__file__).resolve().parents[1] / "tools" / "moved_stub"


def test_the_notice_points_to_the_new_address_and_drops_the_old_service_worker():
    page = (STUB / "index.html").read_text()
    assert page == (STUB / "404.html").read_text()
    assert 'href="https://mzcommons.github.io/mzlab/"' in page and "freeesta.github.io" not in page
    assert "unregister()" in page and "/mzlab/" in page
    sw = (STUB / "sw.js").read_text()
    assert "registration.unregister()" in sw and "caches.delete" not in sw
    assert (STUB / ".nojekyll").exists()


def test_the_app_tries_the_new_site_before_the_old_one():
    src = (Path(__file__).resolve().parents[1] / "crates/mzlab-desktop/src/update.rs").read_text()
    assert "pub const SITES: [&str; 2] = [SITE_NEW, SITE_OLD];" in src
    conf = (Path(__file__).resolve().parents[1] / "crates/mzlab-desktop/tauri.conf.json").read_text()
    assert conf.index("mzCommons/mzlab/releases") < conf.index("Freeesta/mzlab/releases")
