"""The user documentation (docs/manual/, tools/build_manual.py): it builds with no problem, every page is reachable from the sidebar,
the pages carry no inline script and no word the public documentation never uses, and the site links to it."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import build_manual  # noqa: E402
import manual_md  # noqa: E402
import manual_search  # noqa: E402


def test_sources_are_clean():
    assert build_manual.build(None) == []


def test_build_writes_every_page(tmp_path):
    out = tmp_path / "docs"
    assert build_manual.build(out) == []
    order = [p for _, pages in build_manual.summary() for _, p in pages]
    for p in order:
        page = (out / (p[:-3] + ".html")).read_text(encoding="utf-8")
        assert not re.search(r"<script(?![^>]*\bsrc=)", page), p   # only the two files of the search, never inline code
        assert "script-src 'self'" in page and "connect-src" not in page, p
        for href in re.findall(r'href="([^"]+)"', page):
            if href.startswith(("http", "#")) or href.endswith("app-icon.svg"):
                continue
            target = (out / p).parent / href.split("#")[0]
            assert target.resolve().is_file(), f"{p}: {href}"
        for src in re.findall(r'src="([^"]+)"', page):
            assert ((out / p).parent / src).resolve().is_file(), f"{p}: {src}"
    assert (out / "index.html").is_file() and (out / "manual.css").is_file()
    assert (out / "search.js").is_file() and (out / "search-data.js").is_file()


def test_search_index(tmp_path):
    """Every page is in the index, every entry points at a real anchor, the index stays small."""
    out = tmp_path / "docs"
    assert build_manual.build(out) == []
    data = (out / "search-data.js").read_text(encoding="utf-8")
    assert data.startswith("window.MZ_DOCS=[") and len(data.encode()) < 150_000
    entries = json.loads(data[len("window.MZ_DOCS="):].rstrip(";\n"))
    order = [p[:-3] + ".html" for _, pages in build_manual.summary() for _, p in pages]
    assert {e[0] for e in entries} == set(order)
    for url, hid, title, head, text in entries:
        assert title and head
        if hid:
            assert f'id="{hid}"' in (out / url).read_text(encoding="utf-8"), (url, hid)
        assert not re.search(r"[`*|]|\]\(", text), (url, hid)   # no Markdown marks left in the text


def test_search_plain_text():
    e = manual_search.sections("a/b.md", "# T\n\nSee [the map](map.md) and `code`.\n\n## Part one\n\n| a | b |\n|---|---|\n| x | y |\n\n```\n# not a heading\n```\n")
    assert e[0] == ["a/b.html", "", "T", "T", "See the map and code."]
    assert e[1][:4] == ["a/b.html", "part-one", "T", "Part one"] and "x y" in e[1][4] and "# not a heading" in e[1][4]


def test_forbidden_words_are_caught():
    assert build_manual.check_words("x.md", "Open the Flow tab")
    assert build_manual.check_words("x.md", "it is better than the others")
    assert not build_manual.check_words("x.md", "a workflow with the flow rate of the pump")


def test_markdown_subset():
    title, body, heads, links = manual_md.render("# T\n\n## A b\n\nSee [x](y.md#a-b) and `<b>`.\n\n- one\n  more\n- two\n")
    assert title == "T" and heads == [(2, "a-b", "A b")] and links == ["y.md#a-b"]
    assert '<a href="y.html#a-b">x</a>' in body and "<code>&lt;b&gt;</code>" in body
    assert "<ul><li>one more</li><li>two</li></ul>" in body


def test_site_links_to_the_documentation():
    url = "https://freeesta.github.io/mzlab/docs/"
    assert url in (ROOT / "mzlab" / "web" / "help.js").read_text(encoding="utf-8")
    assert url in (ROOT / "mzlab" / "web" / "index.html").read_text(encoding="utf-8")
    assert "tools/build_manual.py --out site/docs" in (ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")
