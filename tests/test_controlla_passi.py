"""tools/controlla_passi.py: every Flow step has a list line in docs/agenti/cli-passi.md (real tree), and a missing or prose-only id is listed (small tree)."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import controlla_passi as c  # noqa: E402


def tree(tmp: Path, doc: str) -> Path:
    (tmp / "docs/agenti").mkdir(parents=True)
    (tmp / "docs/schemi").mkdir(parents=True)
    (tmp / "docs/schemi/steps-1.json").write_text(json.dumps([{"id": "a.one"}, {"id": "a.two"}]))
    (tmp / "docs/schemi/steps-b-1.json").write_text(json.dumps([{"id": "b.three"}]))
    (tmp / "docs/agenti/cli-passi.md").write_text(doc)
    return tmp


def test_every_step_of_the_real_tree_has_a_line():
    assert c.missing(c.ROOT) == []


def test_lines_with_or_without_version_count(tmp_path):
    root = tree(tmp_path, "# x\n- `a.one` (`f.rs`): x.\n- `a.two@2`, `b.three`: y.\n")
    assert c.missing(root) == []


def test_missing_step_and_prose_mention_are_listed(tmp_path):
    root = tree(tmp_path, "# x\nSee `b.three`.\n- `a.one`: x.\n  `a.two` in a continuation line.\n")
    assert c.missing(root) == ["a.two", "b.three"]
