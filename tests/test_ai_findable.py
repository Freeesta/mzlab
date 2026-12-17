"""The one-line summary of mzLab is the same in the page `<meta name="description">`, in every docs page, and the README links the questions page."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import build_manual  # noqa: E402


def test_the_site_description_is_the_summary_and_the_page_has_no_second_tag():
    """The published page gets its description tag from build_site.preview_tags(); a second one in index.html would give two tags."""
    import build_site
    assert build_site.DESCRIPTION == build_manual.SUMMARY and build_manual.SUMMARY in build_site.preview_tags()
    assert 'name="description"' not in (ROOT / "mzlab" / "web" / "index.html").read_text(encoding="utf-8")


def test_the_summary_is_one_short_plain_sentence_pair():
    s = build_manual.SUMMARY
    assert len(s) < 200 and s.count(". ") == 1 and "—" not in s


def test_the_readme_links_the_questions_page_and_the_similar_projects_table_is_in_docs():
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    assert "docs/questions.md" in readme and "## Similar projects" not in readme
    page = (ROOT / "docs" / "similar-projects.md").read_text(encoding="utf-8")
    assert "similar-projects.md" in (ROOT / "docs" / "questions.md").read_text(encoding="utf-8")
    assert (ROOT / "docs" / "questions.md").is_file() and (ROOT / "docs" / "community" / "ai-visibility.md").is_file()
    rows = [r for r in page.splitlines() if r.startswith("| [")]
    assert rows and all(re.search(r"\]\(https://[^)]+\)", r) for r in rows), "every other project in the table has a link"
