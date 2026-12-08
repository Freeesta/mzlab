"""tools/js_min.py: what the built site ships in place of each first-party script. The cases are the traps of a shrinker
(regular expressions against division, template literals, automatic semicolons); tools/js_min_check.mjs proves the whole tree on Node."""
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import js_min  # noqa: E402


@pytest.mark.parametrize("src, out", [
    ("// head\nvar a = 1; // tail\n", "var a=1;\n"),
    ("/* one */ var  b =  2 ;", "var b=2;\n"),
    ("x = a / b / c", "x=a/b/c\n"),
    ("r = /[/]\\/ +/g // c\n.test(s)", "r=/[/]\\/ +/g.test(s)\n"),
    ("return /a b/.test(s)", "return/a b/.test(s)\n"),
    ("s = 'it''s' + \"// not a comment\" + '/* nor */'", "s='it''s'+\"// not a comment\"+'/* nor */'\n"),
    ("t = `a  ${ {k: 1}.k }  b ${`in ${ 1 }`} // c`", "t=`a  ${{k:1}.k}  b ${`in ${1}`} // c`\n"),
    ("a = b\n++c", "a=b\n++c\n"),
    ("return\nx", "return\nx\n"),
    ("a = b + +c - -d", "a=b+ +c- -d\n"),
    ("n = 1 .toString()", "n=1 .toString()\n"),
    ("x = {\n  a: 1,\n  b: 2\n}\nf()", "x={a:1,b:2}\nf()\n"),
    ("a = 1 /* spans\n lines */ b = 2", "a=1\nb=2\n"),
    ("/*! keep me */\nvar c;", "/*! keep me */\nvar c;\n"),
    ("f(a)\n  .then(b)\n  .catch(c)", "f(a).then(b).catch(c)\n"),
    ("o = a?.b ?? c ? .5 : 1", "o=a?.b??c?.5:1\n"),
])
def test_shrink(src, out):
    assert js_min.minify(src) == out


@pytest.mark.parametrize("src", ["s = 'open", "t = `open ${a", "r = /open\n", "/* open"])
def test_unreadable_script_is_refused(src):
    with pytest.raises(js_min.JsError):
        js_min.minify(src)


def test_every_script_of_the_page_shrinks_once_and_for_all():
    """Each first-party script shrinks (nothing unreadable), and shrinking again changes nothing."""
    files = js_min.site_scripts(ROOT / "mzlab" / "web")
    assert len(files) > 100
    for f in files:
        once = js_min.minify(f.read_text(encoding="utf-8"))
        assert js_min.minify(once) == once, f
