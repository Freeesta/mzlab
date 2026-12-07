"""Safe shrinking of the first-party scripts of the built site: comments go, indentation and blank lines go, spaces stay only
where two tokens would otherwise merge, and a line break stays wherever it can change the meaning (automatic semicolons, `return`,
postfix `++`). Names, strings, template literals and regular expressions are never touched, so the code runs the same.
Kept comments: `/*! ... */`, `@license`/`@preserve`, `//# sourceURL=`/`sourceMappingURL=`. Stdlib only; `tools/js_min_check.mjs` proves on
Node + acorn that every shrunk script parses to the same tree as its source.

    python3 tools/js_min.py --pairs mzlab/web /tmp/min | NODE_PATH=<dir with acorn> node tools/js_min_check.mjs
"""
from __future__ import annotations

import argparse
import re
from pathlib import Path

# a regular expression may start here (after these keywords, or after any punctuator but `)`, `]`, `}` and postfix `++`/`--`)
_RE_AFTER_WORD = {"return", "typeof", "instanceof", "in", "of", "new", "delete", "void", "throw", "case", "do", "else", "yield", "await"}
_TOKEN = re.compile(r"""
    (?P<nl>[\r\n  ]+)
  | (?P<ws>[ \t\f\v﻿ ]+)
  | (?P<line>//[^\r\n  ]*)
  | (?P<block>/\*.*?(?:\*/|\Z))
  | (?P<str>"(?:[^"\\\r\n]|\\(?:\r\n|.|\n))*"|'(?:[^'\\\r\n]|\\(?:\r\n|.|\n))*')
  | (?P<num>0[xXbBoO][0-9A-Fa-f_]+n?|(?:\d[\d_]*\.?[\d_]*|\.\d[\d_]*)(?:[eE][+-]?\d[\d_]*)?n?)
  | (?P<word>(?:[A-Za-z0-9_$\u0080-￿]|\\u[0-9A-Fa-f{])(?:[A-Za-z0-9_$\u0080-￿]|\\u[0-9A-Fa-f{}]+)*)
  | (?P<punct>>>>=|\.\.\.|===|!==|\*\*=|<<=|>>=|>>>|&&=|\|\|=|\?\?=|=>|==|!=|<=|>=|&&|\|\||\?\?|\?\.(?!\d)|\+\+|--|\+=|-=|\*=|/=|%=|&=|\|=|\^=|\*\*|<<|>>|[{}()\[\];,<>+\-*/%&|^!~?:=.@#])
""", re.X | re.S)
_WORDCH = re.compile(r"[A-Za-z0-9_$\\\u0080-￿]")
_KEEP = re.compile(r"^/\*!|@license|@preserve|^//[#@] source(?:URL|MappingURL)=")
# a line break can go after these (no automatic semicolon is ever needed there)...
_JOIN_AFTER = {";", "{", ",", "(", "[", "=", ":", "?", "&&", "||", "??", "=>", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "==", "===", "!=", "!==", "<", ">", "<=", ">=", "*", "%", "&", "|", "^", "!", "~", "...", "?."}
# ...and before these, unless the token before is a word ending a restricted production (`return`, `break` ...)
_JOIN_BEFORE = {"}", ")", "]", ",", ";", ":", "?", ".", "?.", "=", "==", "===", "!=", "!==", "&&", "||", "??", "=>", "*", "%", "&", "|", "^", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^="}
_RESTRICTED = {"return", "break", "continue", "throw", "yield", "async", "let", "get", "set", "static"}


class JsError(ValueError):
    pass


def _scan_regex(src: str, i: int) -> int:
    """End (exclusive) of the regular expression literal starting with `/` at i, flags included."""
    j, cls, n = i + 1, False, len(src)
    while j < n:
        c = src[j]
        if c == "\\":
            j += 2
            continue
        if c in "\r\n":
            raise JsError(f"unterminated regular expression at {i}")
        if cls:
            cls = c != "]"
        elif c == "[":
            cls = True
        elif c == "/":
            j += 1
            while j < n and _WORDCH.match(src[j]):
                j += 1
            return j
        j += 1
    raise JsError(f"unterminated regular expression at {i}")


def _scan_template(src: str, i: int) -> tuple[int, bool]:
    """From i (just after a backtick or a closing `}` of `${`), the end of this template chunk and whether it stopped at `${`."""
    j, n = i, len(src)
    while j < n:
        c = src[j]
        if c == "\\":
            j += 2
        elif c == "`":
            return j + 1, False
        elif c == "$" and src.startswith("${", j):
            return j + 2, True
        else:
            j += 1
    raise JsError(f"unterminated template literal at {i}")


def tokens(src: str):
    """(kind, text) of every token: nl, ws, line, block, str, tpl, re, word, punct. Raises JsError on what it cannot read."""
    i, n = 0, len(src)
    prev = ""            # last significant token, to tell a regular expression from a division
    prev_kind = ""
    depth: list[int] = []   # for every open `${`, the brace depth at which it closes
    braces = 0
    while i < n:
        c = src[i]
        if c == "`" or (c == "}" and depth and depth[-1] == braces):
            if c == "}":
                depth.pop()
            j, opened = _scan_template(src, i + 1)
            if opened:
                depth.append(braces)
            yield "tpl", src[i:j]
            prev, prev_kind, i = src[j - 1], "tpl" if not opened else "punct", j
            if opened:
                prev = "${"
            continue
        if c == "/" and not src.startswith(("//", "/*"), i):
            regex = (prev_kind == "punct" and prev not in (")", "]", "}", "++", "--")) or prev_kind == "" or (prev_kind == "word" and prev in _RE_AFTER_WORD)
            if regex:
                j = _scan_regex(src, i)
                yield "re", src[i:j]
                prev, prev_kind, i = src[i:j], "re", j
                continue
        m = _TOKEN.match(src, i)
        if not m:
            raise JsError(f"cannot read {src[i:i + 20]!r} at {i}")
        kind, text = m.lastgroup, m.group()
        if kind == "block" and (len(text) < 4 or not text.endswith("*/")):
            raise JsError(f"unterminated comment at {i}")
        if kind == "punct":
            braces += {"{": 1, "}": -1}.get(text, 0)
        if kind in ("word", "num", "punct", "str"):
            prev, prev_kind = text, kind
        yield kind, text
        i = m.end()
    if depth:
        raise JsError("unterminated template literal")


def _need_space(a: str, b: str) -> bool:
    """Whether two tokens written side by side would read as something else."""
    x, y = a[-1], b[0]
    if _WORDCH.match(x) and _WORDCH.match(y):
        return True
    if (x == "+" and y == "+") or (x == "-" and y == "-") or (x == "/" and y in "/*"):
        return True
    if y == "." and re.fullmatch(r"[\d_]+", a):
        return True     # `1 .toString()`
    return x == "<" and b.startswith("!--") or a.endswith("--") and y == ">"


def minify(src: str) -> str:
    """The script without comments and needless white space; the same tokens in the same order."""
    out: list[str] = []
    last = ""          # last token written
    gap = ""           # "" none, " " space, "\n" line break seen since `last`
    for kind, text in tokens(src):
        if kind in ("ws",):
            gap = gap or " "
            continue
        if kind == "nl" or (kind == "block" and re.search(r"[\r\n  ]", text) and not _KEEP.search(text)):
            gap = "\n"
            continue
        if kind in ("line", "block") and not _KEEP.search(text):
            if kind == "line":
                continue
            gap = gap or " "
            continue
        if last:
            if gap == "\n" and not (last in _JOIN_AFTER or (text in _JOIN_BEFORE and last not in _RESTRICTED)):
                out.append("\n")
            elif (gap or kind in ("line", "block")) and _need_space(last, text):
                out.append(" ")
            elif gap and kind == "line":
                out.append(" ")
        out.append(text)
        if kind == "line":
            out.append("\n")
            last, gap = "", ""
            continue
        last, gap = text, ""
    if gap == "\n" or out and out[-1] != "\n":
        out.append("\n")
    return "".join(out).lstrip("\n")


# third-party code (kept as its authors ship it, licence notices included) and data that is not code of ours
SKIP_DIRS = ("vendor", "librerie", "esempi")
# written by build_site.py and read back as text by tools and tests (`MZLAB_COMMIT = "..."`): three lines, no comments
SKIP_FILES = ("version.js",)


def site_scripts(static: Path) -> list[Path]:
    """The first-party scripts under the `static/` folder of a built site."""
    return [f for f in sorted(static.rglob("*")) if f.suffix in (".js", ".mjs") and f.is_file() and f.relative_to(static).parts[0] not in SKIP_DIRS
            and f.relative_to(static).as_posix() not in SKIP_FILES]


def shrink_site(static: Path) -> tuple[int, int]:
    """Shrinks every first-party script of the built site in place; (bytes before, bytes after)."""
    before = after = 0
    for f in site_scripts(static):
        src = f.read_text(encoding="utf-8")
        try:
            out = minify(src)
        except JsError as e:
            raise SystemExit(f"{f}: {e}")
        before += len(src.encode())
        after += len(out.encode())
        f.write_text(out, encoding="utf-8")
    return before, after


def main() -> None:
    ap = argparse.ArgumentParser(description="Shrink the first-party scripts of a web folder (comments and needless white space).")
    ap.add_argument("--pairs", nargs=2, metavar=("SRC", "OUT"), required=True,
                    help="shrink every script of SRC into OUT (same relative paths) and print 'source<TAB>shrunk' per script, for js_min_check.mjs")
    a = ap.parse_args()
    src, out = (Path(p) for p in a.pairs)
    for f in site_scripts(src):
        o = out / f.relative_to(src)
        o.parent.mkdir(parents=True, exist_ok=True)
        o.write_text(minify(f.read_text(encoding="utf-8")), encoding="utf-8")
        print(f"{f}\t{o}")


if __name__ == "__main__":
    main()
