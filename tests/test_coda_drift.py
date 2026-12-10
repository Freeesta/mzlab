"""tools/coda_drift.py: the Queue section of a PR against CODA.md and CODA-2.md (no network)."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import coda_drift as d  # noqa: E402

BODY = """text

## Queue
Remove: ROW-ONE, ROW-TWO (done here)
Add: NEW-ROW, OTHER-ROW (needs first: ROW-ONE)

### NEW-ROW
Read docs/coda/BRIEF.md.
Goal.

---
_Generated_
"""


def test_parse_reads_remove_add_and_prompts():
    i = d.parse(BODY)
    assert i["remove"] == ["ROW-ONE", "ROW-TWO"]
    assert i["add"] == ["NEW-ROW", "OTHER-ROW"]
    assert i["prompts"] == {"NEW-ROW"}
    assert d.parse("no section") is None


def pr(n, body, merged=True, title="Task"):
    return {"number": n, "title": title, "body": body, "merged_at": "2026-12-10T00:00:00Z" if merged else None,
            "head": {"ref": "claude/x"}}


def test_merged_pr_gaps_are_reported():
    out = d.findings([pr(1, BODY)], {"ROW-ONE"}, set())
    assert any("remove row `ROW-ONE`" in f for f in out)
    assert not any("ROW-TWO" in f for f in out)
    assert any("`NEW-ROW`" in f and "in its body" in f for f in out)
    assert any("`OTHER-ROW`" in f and "missing" in f for f in out)


def test_open_pr_needs_a_prompt_for_each_added_row():
    out = d.findings([pr(2, BODY, merged=False)], set(), set())
    assert len(out) == 1 and "OTHER-ROW` has no" in out[0]


def test_title_hint_and_missing_section():
    out = d.findings([pr(3, "nothing", title="Fix it"), pr(5, "## Queue\nRemove: none\n", title="Do ROW-ONE")], {"ROW-ONE"}, set())
    assert not [o for o in out if o.startswith("#3")]
    assert any("`ROW-ONE` is named by merged #5" in o for o in out)


def test_queue_ids_reads_both_queue_files(tmp_path):
    c = tmp_path / "docs/coda"
    (c / "prompt").mkdir(parents=True)
    (c / "CODA.md").write_text("| id | p | n | x |\n|---|---|---|---|\n| AA | `docs/coda/prompt/AA.md` | - | n |\n")
    (c / "CODA-2.md").write_text("| id | p | n | x |\n|---|---|---|---|\n| BB | `docs/coda/prompt/BB.md` | AA | n |\n")
    (c / "prompt/AA.md").write_text("x")
    rows, files = d.queue_ids(tmp_path)
    assert rows == {"AA", "BB"} and files == {"AA"}
