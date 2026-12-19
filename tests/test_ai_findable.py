"""The one-line summary of mzLab is the description of the page and of the docs home, each docs page has its own line and canonical address,
the site has a sitemap and schema.org data, and the README links the questions page."""
import json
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


def test_each_search_console_code_is_one_meta_tag_on_the_page():
    """Google reads the ownership tag only in the head of the start page; a code typed in index.html too would give two tags."""
    import build_site
    tags = build_site.preview_tags()
    for name, code in build_site.SEARCH_VERIFY:
        assert tags.count(f'<meta name="{name}" content="{code}">') == 1
        assert name not in (ROOT / "mzlab" / "web" / "index.html").read_text(encoding="utf-8")


def test_the_summary_is_one_short_plain_sentence_pair():
    s = build_manual.SUMMARY
    assert len(s) < 200 and s.count(". ") == 1 and "—" not in s


def test_the_readme_links_the_published_questions_page_and_the_similar_projects_table_is_in_docs():
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    assert "docs/manual/start/questions.md" in readme and "## Similar projects" not in readme
    assert "(start/questions.md)" in (ROOT / "docs" / "manual" / "SUMMARY.md").read_text(encoding="utf-8"), "the questions page is published with the docs"
    page = (ROOT / "docs" / "similar-projects.md").read_text(encoding="utf-8")
    assert "similar-projects.md" in (ROOT / "docs" / "manual" / "start" / "questions.md").read_text(encoding="utf-8")
    assert "manual/start/questions.md" in (ROOT / "docs" / "questions.md").read_text(encoding="utf-8"), "old links to docs/questions.md still lead there"
    rows = [r for r in page.splitlines() if r.startswith("| [")]
    assert rows and all(re.search(r"\]\(https://[^)]+\)", r) for r in rows), "every other project in the table has a link"


def test_each_docs_page_has_its_own_description_and_canonical_address():
    page = (ROOT / "docs" / "manual" / "start" / "open.md").read_text(encoding="utf-8")
    d = build_manual.describe(page)
    assert 80 <= len(d) <= 160 and "[" not in d and d != build_manual.SUMMARY
    html = build_manual.page_html("start/open.md", "Open mzLab", "", [], [], [("Open mzLab", "start/open.md")], d)
    assert '<link rel="canonical" href="https://mzcommons.github.io/mzlab/docs/start/open.html">' in html
    assert build_manual.canonical("index.md") == build_manual.SITE + "docs/"


def test_the_sitemap_lists_the_page_and_every_docs_page_and_the_json_ld_parses(tmp_path):
    import build_site
    build_site.write_sitemap(tmp_path)
    xml = (tmp_path / "sitemap.xml").read_text(encoding="utf-8")
    pages = [p for _, ps in build_manual.summary() for _, p in ps]
    import build_public
    assert f"<loc>{build_site.SITE_URL}</loc>" in xml and xml.count("<url>") == len(pages) + len(build_public.urls()) + 1
    tag = build_site.json_ld()
    data = json.loads(re.search(r"<script type=\"application/ld\+json\">(.*)</script>", tag, re.S).group(1))
    assert data["@type"] == "SoftwareApplication" and data["description"] == build_manual.SUMMARY and len(data["author"]) == 1


def test_the_phone_about_text_is_the_summary():
    """The only descriptive paragraph in the static page (the phone «What is mzLab» block) says the same as the summary."""
    cat = (ROOT / "mzlab" / "web" / "lang" / "en" / "phone.js").read_text(encoding="utf-8")
    text = re.search(r'"phone\.about\.text": "([^"]+)"', cat).group(1)
    assert text == build_manual.SUMMARY.replace("mzLab is free", "Free", 1)
