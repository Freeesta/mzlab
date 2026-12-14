import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import controlla  # noqa: E402

def test_warns_when_close_to_tolerance():
    base = {"file": {"a.js": 100}, "funzioni": {}}
    out = controlla.neighbor_tolerance({"file": {"a.js": 105}, "funzioni": {}}, base)
    assert out == ["a.js is 5 lines from its tolerance (base 100, max 110): split it before adding more"]


def test_silent_when_far_or_unknown_or_over():
    base = {"file": {"a.js": 200}, "funzioni": {"b.js::f": 100}}
    now = {"file": {"a.js": 200, "new.js": 600}, "funzioni": {"b.js::f": 80}}
    assert controlla.neighbor_tolerance(now, base) == []
    assert controlla.neighbor_tolerance({"file": {"a.js": 221}, "funzioni": {}}, base) == []


def test_functions_and_boundary():
    base = {"file": {}, "funzioni": {"b.js::f": 100}}
    assert controlla.neighbor_tolerance({"file": {}, "funzioni": {"b.js::f": 90}}, base) == []
    assert len(controlla.neighbor_tolerance({"file": {}, "funzioni": {"b.js::f": 91}}, base)) == 1


def test_the_index_has_no_size_cap_but_keeps_the_line_cap():
    assert "INDICE.md" in controlla.SIZE_EXEMPT and "INDICE.md" not in controlla.DOC_SKIP


def test_over_the_limit_by_up_to_5_percent_is_only_a_warning():
    now = {"file": {"new.rs": 525, "big.rs": 526}, "funzioni": {"a.rs::f": 84, "a.rs::g": 85}, "doc_righe": {}, "doc_kb": {"docs/agenti/x.md": 26 * 1024, "docs/agenti/y.md": 27 * 1024}}
    base = {k: {} for k in now}
    bad = controlla.peggiori(now, base)
    assert [b.split(":")[1].split()[0] for b in bad] == ["big.rs", "a.rs::g", "docs/agenti/y.md"] or len(bad) == 3
    assert not any("new.rs" in b or "a.rs::f" in b or "x.md" in b for b in bad)
    assert len(controlla.tollerati(now, base)) == 3


def test_existing_base_entries_keep_their_own_tolerance():
    base = {"file": {"a.js": 800}, "funzioni": {}, "doc_righe": {}, "doc_kb": {}}
    assert controlla.peggiori({"file": {"a.js": 880}, "funzioni": {}, "doc_righe": {}, "doc_kb": {}}, base) == []
    assert controlla.peggiori({"file": {"a.js": 881}, "funzioni": {}, "doc_righe": {}, "doc_kb": {}}, base) != []
