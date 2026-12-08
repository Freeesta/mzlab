"""Safe shrinking of the first-party style sheets of the built site: the comments between statements go, and so do the indentation
and the blank lines between statements. A statement boundary is the start of the sheet or a `{`, `}` or `;` outside strings, `url(...)`
and brackets; the white space after it shrinks to one line break and a comment standing there is dropped. Nothing inside a selector or a
value is touched (a custom property keeps its text as written), so the sheet parses to the same rules. Kept comments: `/*! ... */`.
Stdlib only.

    python3 tools/css_min.py FILE.css        # prints the shrunk sheet
"""
from __future__ import annotations

import sys
from pathlib import Path

SKIP_DIRS = ("vendor/", "librerie/", "esempi/")     # not ours, or data


class CssError(ValueError):
    """A sheet the shrinker refuses: unterminated comment or string."""


def minify(src: str) -> str:
    out: list[str] = []
    i, n = 0, len(src)
    depth = 0            # ( and [ : a `;` or brace inside them is not a boundary (url(data:...;base64,...), [attr="}"])
    boundary = True      # nothing but white space and dropped comments since the start, `{`, `}` or `;`
    custom = False       # the statement begins with `--`: a custom property, whose value is kept as written
    while i < n:
        c = src[i]
        if c == "/" and src.startswith("/*", i):
            end = src.find("*/", i + 2)
            if end < 0:
                raise CssError("unterminated comment")
            if boundary and not src.startswith("/*!", i):
                i = end + 2
                continue
            out.append(src[i:end + 2])
            i = end + 2
            continue
        if c in " \t\r\n\f":
            j = i
            while j < n and src[j] in " \t\r\n\f":
                j += 1
            if boundary:
                # between statements: one line break (none at the very start), whatever the run was
                if out:
                    if out[-1] != "\n":
                        out.append("\n")
            else:
                out.append(src[i:j])
            i = j
            continue
        if c in "\"'":
            j = i + 1
            while j < n and src[j] != c:
                if src[j] == "\\":
                    j += 1
                elif src[j] == "\n":
                    raise CssError("unterminated string")
                j += 1
            if j >= n:
                raise CssError("unterminated string")
            out.append(src[i:j + 1])
            i = j + 1
            if boundary:
                custom = False
            boundary = False
            continue
        if c == "\\" and i + 1 < n:
            out.append(src[i:i + 2])
            i += 2
            if boundary:
                custom = False
            boundary = False
            continue
        if boundary:
            custom = src.startswith("--", i)
        if c in "([":
            depth += 1
        elif c in ")]":
            depth = max(0, depth - 1)
        elif c == "{" and depth == 0 and custom:
            raise CssError("a brace in a custom property value: its text would not stay as written")
        out.append(c)
        i += 1
        boundary = depth == 0 and c in "{};"
    text = "".join(out).rstrip("\n")
    return text + "\n" if text else ""


def site_sheets(static: Path) -> list[Path]:
    return [f for f in sorted(static.rglob("*.css")) if not f.relative_to(static).as_posix().startswith(SKIP_DIRS)]


def shrink_site(static: Path) -> tuple[int, int]:
    """Shrinks every first-party style sheet of the built site in place; (bytes before, bytes after)."""
    before = after = 0
    for f in site_sheets(static):
        src = f.read_text(encoding="utf-8")
        try:
            out = minify(src)
        except CssError as e:
            raise SystemExit(f"{f}: {e}")
        before += len(src.encode())
        after += len(out.encode())
        f.write_text(out, encoding="utf-8")
    return before, after


if __name__ == "__main__":
    sys.stdout.write(minify(Path(sys.argv[1]).read_text(encoding="utf-8")))
