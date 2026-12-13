"""Offline checks for task specifications, independent of the GitHub backlog."""
from tools import controlla_coda as cc

OK = cc.BRIEF_LINE + "\n\n# X\n\n" + "\n\n".join(f"{s} text" for s in cc.SECTIONS) + "\n"


def make(tmp_path, prompts, brief=True):
    d = tmp_path / "docs/coda"
    (d / "prompt").mkdir(parents=True)
    if brief:
        (d / "BRIEF.md").write_text("brief\n", encoding="utf-8")
    for pid, body in prompts.items():
        (d / "prompt" / f"{pid}.md").write_text(body, encoding="utf-8")
    return tmp_path


def test_archived_prompts_need_no_active_queue_entry(tmp_path):
    assert cc.peggiori(make(tmp_path, {"AA-ONE": OK, "BB": OK})) == []
    assert cc.peggiori() == []


def test_a_prompt_without_the_brief_line_or_too_big_fails(tmp_path):
    root = make(tmp_path, {"AA-ONE": "Goal.\n", "BB": OK + "x" * cc.MAX_PROMPT})
    bad = cc.peggiori(root)
    assert any("exactly" in b for b in bad) and any("over 3500" in b for b in bad)


def test_the_brief_line_must_be_equal_not_a_prefix(tmp_path):
    root = make(tmp_path, {"AA": OK.replace("BRIEF.md.", "BRIEF.mdx.", 1)})
    assert any("exactly" in b for b in cc.peggiori(root))
    assert cc.peggiori(make(tmp_path / "ok", {"AA": "  " + OK})) == []


def test_a_prompt_without_a_required_section_fails(tmp_path):
    for i, sec in enumerate(cc.SECTIONS):
        root = make(tmp_path / f"sec{i}", {"AA": OK.replace(sec, "text")})
        assert any(f"missing the section {sec}" in b for b in cc.peggiori(root)), sec


def test_long_and_lower_case_prompt_ids_fail(tmp_path):
    bad = " ".join(cc.peggiori(make(tmp_path, {"A" * (cc.MAX_ID + 1): OK, "low-er": OK})))
    assert "at most 24" in bad and "`low-er`" in bad


def test_missing_or_oversized_brief_fails(tmp_path):
    root = make(tmp_path, {"AA": OK}, brief=False)
    assert any("BRIEF.md: missing" in b for b in cc.peggiori(root))
    (root / "docs/coda/BRIEF.md").write_text("x" * (cc.MAX_BRIEF + 1))
    assert any("BRIEF.md" in b and "over 6000" in b for b in cc.peggiori(root))
