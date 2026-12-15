"""The one-line summary of mzLab is the same in the page `<meta name="description">`, in every docs page, and the README links the questions page."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import build_manual  # noqa: E402


def test_the_site_page_carries_the_summary():
    html = (ROOT / "mzlab" / "web" / "index.html").read_text(encoding="utf-8")
    assert f'<meta name="description" content="{build_manual.SUMMARY}">' in html


def test_the_summary_is_one_short_plain_sentence_pair():
    s = build_manual.SUMMARY
    assert len(s) < 200 and s.count(". ") == 1 and "—" not in s


def test_the_readme_links_the_questions_page_and_the_similar_projects_table():
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    assert "docs/questions.md" in readme and "## Similar projects" in readme
    assert (ROOT / "docs" / "questions.md").is_file() and (ROOT / "docs" / "community" / "ai-visibility.md").is_file()
    rows = [r for r in readme.split("## Similar projects")[1].split("## Development")[0].splitlines() if r.startswith("| [")]
    assert rows and all(re.search(r"\]\(https://[^)]+\)", r) for r in rows), "every other project in the table has a link"
