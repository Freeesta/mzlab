"""The subject of a rule that has `:has()` before it must name something. `X:has(...) > :not(legend)` ends on a compound with no tag, class, id or
attribute, so Chromium cannot tell which elements the rule may reach: every small write anywhere in the page (a readout text, a tooltip, a hidden flag)
then restyles the whole panel around it, 83 elements and about 0.3 ms per write against 5 and 0.06 ms (Data view, tests_e2e/e2e_hover_restyle.py).
When the subject cannot name anything, a class set in the markup takes the place of the `:has()`."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIP = {"vendor", "esempi", "lang"}


def split_top(text, seps):
    """`text` cut at the characters of `seps` that are outside every bracket."""
    parts, depth, cur = [], 0, ""
    for ch in text:
        if ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        if depth == 0 and ch in seps:
            parts.append(cur)
            cur = ""
        else:
            cur += ch
    return [p for p in parts + [cur] if p.strip()]


def strip_call(text, name):
    """`text` without every `name(...)` group, nested brackets included."""
    out, i = "", 0
    while i < len(text):
        if text.startswith(name + "(", i):
            depth, i = 1, i + len(name) + 1
            while i < len(text) and depth:
                depth += {"(": 1, ")": -1}.get(text[i], 0)
                i += 1
        else:
            out += text[i]
            i += 1
    return out


def names_something(compound):
    """True when the compound has a tag, a class, an id or an attribute outside `:not()`; what `:is()` and `:where()` hold counts."""
    c = strip_call(compound, ":not")
    c = re.sub(r":(?:is|where)\(", "(", c)
    c = re.sub(r"::?[a-z-]+(?=\(|$|[^a-z-])", "", c).replace("(", " ").replace(")", " ")
    return bool(re.search(r"[A-Za-z.#\[]", c))


def nameless_after_has(selector):
    """The complex selectors of `selector` with a `:has()` before the last compound and a last compound that names nothing."""
    bad = []
    for one in split_top(selector, ","):
        parts = split_top(one.strip(), " >+~")
        if len(parts) > 1 and any(":has(" in p for p in parts[:-1]) and not names_something(parts[-1]):
            bad.append(one.strip())
    return bad


def selectors():
    """(file, selector) of every style rule with `:has(`: the style sheets of the site and the CSS written inside its scripts."""
    for root in ("mzlab/web", "TP_Mine", "flow"):
        for f in sorted((ROOT / root).rglob("*")):
            if not f.is_file() or f.suffix not in (".css", ".js") or SKIP & set(f.relative_to(ROOT).parts) or f.name == "elements.js":
                continue
            text = f.read_text(encoding="utf-8")
            if f.suffix == ".css":
                found = re.findall(r"([^{}]+)\{", re.sub(r"/\*.*?\*/", "", text, flags=re.S))
            else:
                found = re.findall(r"([^{}`'\";]*:has\([^{}`'\";]*)\{", text)
            for s in found:
                if ":has(" in s and not s.lstrip().startswith("@"):
                    yield f.relative_to(ROOT).as_posix(), s.strip()


def test_the_check_tells_the_two_shapes_apart():
    assert nameless_after_has(".pk-sec:has(>.pk-row)>:not(legend)") == [".pk-sec:has(>.pk-row)>:not(legend)"]
    assert nameless_after_has(".a:has(.b) *, .c:has(.d) > :not(legend, .pk-row):hover") == [".a:has(.b) *", ".c:has(.d) > :not(legend, .pk-row):hover"]
    for ok in (".pk-sec.pk-rows>:not(legend)", ".pnl:has(.ppair:hover,.ppair:focus-visible) .cl", "#ctx div:has(.ck)[data-key]::after",
               "dialog :where(label:has(>input[type=radio],>input[type=checkbox]))", ".x:has(+fieldset) > :is(.a, b)", ".pnl .hd:has(.ppair) .arrange-grip",
               "#wtable:has(>#flist:empty):not(:has(>#hrmix:not([hidden])))", ".x:has(.y) [hidden]"):
        assert nameless_after_has(ok) == [], ok


def test_the_site_has_rules_with_has_to_check():
    assert sum(1 for _ in selectors()) >= 10


def test_no_has_rule_ends_on_a_nameless_subject():
    bad = [(f, s) for f, sel in selectors() for s in nameless_after_has(sel)]
    assert not bad, f"`:has()` before a subject that names nothing (give the subject a class, or set a class in the markup instead of `:has()`): {bad}"
