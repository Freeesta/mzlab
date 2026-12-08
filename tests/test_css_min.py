"""tools/css_min.py: what the built site ships in place of each first-party style sheet. Only comments and white space between
statements may go: the cases are the places where a `;` or a brace is not a statement boundary, and every sheet of the page is checked."""
import re
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import css_min  # noqa: E402

SHEETS = sorted((ROOT / "mzlab" / "web").glob("*.css"))


@pytest.mark.parametrize("src, out", [
    ("/* head */\na {\n  color: red; /* tail */\n}\n\n\nb { top: 0 }\n", "a {\ncolor: red;\n}\nb {\ntop: 0 }\n"),
    ("  \n\n a{b:c}", "a{b:c}\n"),
    ("a { b: c;   d: e;\t}", "a {\nb: c;\nd: e;\n}\n"),
    # inside a value or a selector nothing moves: the comment stays, the spaces stay
    ("a { margin: 1px /* x */ 2px;\n  font: a,\n     b; }", "a {\nmargin: 1px /* x */ 2px;\nfont: a,\n     b;\n}\n"),
    ("a,\n  b /* c */ > d { e: f }", "a,\n  b /* c */ > d {\ne: f }\n"),
    # a `;` or a brace inside url(...), brackets or a string is not a boundary
    ("a { background: url(data:image/svg+xml;base64,AA==)   no-repeat; }", "a {\nbackground: url(data:image/svg+xml;base64,AA==)   no-repeat;\n}\n"),
    ("a[title=\"x;  }  /* no */\"] { content: ';  {  ' }", "a[title=\"x;  }  /* no */\"] {\ncontent: ';  {  ' }\n"),
    ("a { content: '\\'; /* no */  '; }", "a {\ncontent: '\\'; /* no */  ';\n}\n"),
    ("@media (min-width: 1px) {\n  /* c */\n  a { b: calc(1px  +  2px); }\n}", "@media (min-width: 1px) {\na {\nb: calc(1px  +  2px);\n}\n}\n"),
    # a custom property keeps its text as written
    (":root {\n  --gap:  4px   8px ;\n  --f: a,\n    b;\n}", ":root {\n--gap:  4px   8px ;\n--f: a,\n    b;\n}\n"),
    ("/*! keep me */\n/* not me */\na{b:c}", "/*! keep me */\na{b:c}\n"),
    ("", ""),
])
def test_cases(src, out):
    assert css_min.minify(src) == out
    assert css_min.minify(out) == out


@pytest.mark.parametrize("src", ["a { b: c } /* open", "a { content: 'open\n }", "a { content: \"open", ":root { --x: { a: b } }"])
def test_refused(src):
    with pytest.raises(css_min.CssError):
        css_min.minify(src)


def bare(text: str) -> str:
    """The sheet without comments and without white space outside strings: equal for two sheets that differ only there."""
    return re.sub(r"""("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')|/\*.*?\*/|\s+""", lambda m: m.group(1) or "", text, flags=re.S)


@pytest.mark.parametrize("sheet", SHEETS, ids=lambda p: p.name)
def test_page_sheets(sheet):
    src = sheet.read_text(encoding="utf-8")
    out = css_min.minify(src)
    assert bare(out) == bare(src)                     # only comments and white space went
    assert css_min.minify(out) == out
    assert len(out.encode()) < len(src.encode())


def test_site_step(tmp_path):
    for rel in ("app.css", "vendor/k/k.css", "esempi/e.css"):
        (tmp_path / rel).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / rel).write_text("/* c */\na {\n  b: c;\n}\n", encoding="utf-8")
    before, after = css_min.shrink_site(tmp_path)
    assert (before, after) == (22, 12)
    assert (tmp_path / "app.css").read_text(encoding="utf-8") == "a {\nb: c;\n}\n"
    assert (tmp_path / "vendor/k/k.css").read_text(encoding="utf-8").startswith("/* c */")
    assert (tmp_path / "esempi/e.css").read_text(encoding="utf-8").startswith("/* c */")
