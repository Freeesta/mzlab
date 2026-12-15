"""docs/users/validation.md: every row has a known status and an evidence link that points to a file of the repository."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs" / "users" / "validation.md"
STATUS = {"checked", "partly", "not yet"}


def rows():
    out = []
    for line in PAGE.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("|") and len(cells) == 4 and cells[0] not in ("Function",) and not set(cells[0]) <= {"-"}:
            out.append(cells)
    return out


def test_the_page_has_rows():
    assert len(rows()) >= 6


def test_every_row_has_a_known_status():
    for fn, _how, status, _ev in rows():
        assert status in STATUS, (fn, status)


def test_every_evidence_link_points_to_a_file():
    for fn, _how, _status, ev in rows():
        m = re.search(r"\]\(([^)#]+)(#[^)]*)?\)", ev)
        assert m, (fn, "no evidence link")
        assert (PAGE.parent / m.group(1)).resolve().is_file(), (fn, m.group(1))


def test_the_page_is_linked_from_readme_and_user_index():
    assert "docs/users/validation.md" in (ROOT / "README.md").read_text(encoding="utf-8")
    assert "validation.md" in (ROOT / "docs" / "users" / "README.md").read_text(encoding="utf-8")


def test_a_reader_row_is_not_checked_while_the_coverage_table_has_unreferenced_files():
    cov = (ROOT / "docs" / "reader-coverage.md").read_text(encoding="utf-8")
    unreferenced = any(re.search(r"\|\s*none\s*\|\s*$", l) for l in cov.splitlines())
    reader = next(r for r in rows() if r[0].startswith("Vendor file readers"))
    assert not (unreferenced and reader[2] == "checked"), "the coverage table still has files with no independent proof"
