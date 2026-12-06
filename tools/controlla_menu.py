"""Menu-label style check, called by tools/controlla_i18n.py: menu labels are short imperatives without articles or demonstratives.

The rule is in docs/agenti/languages.md. A label that legitimately has a determiner goes in MENU_ARTICLE_OK with the reason.
"""
from __future__ import annotations

import re
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"

# House style (docs/agenti/languages.md): menu items, palette commands and button labels are short imperative phrases, verb + object,
# without articles or demonstratives («Reset zoom», not «Reset the zoom»). Menu keys: these families, plus every key a script
# passes as `label:` / `name:` / `menuLabel:` of an entry.
MENU_KEY_RE = re.compile(r"^(ctx\.(?!.*\.(aria|prompt|tip|where|fail|number)$)|cmd\..*\.name$|files\.ctx\.|draw\.(sub\.)?ctx\.|draw\.(part|multi)\.remove$|.*\.menu(\.|$)|.*\.menu[A-Z])")
# Button labels of dialogs and side panels (and icon-only button names) that follow the same style; extend, never shrink.
BUTTON_KEYS = frozenset("""
avviso.close bn.bar.addcell bn.idn.search bn.idn.site bn.sub.add calc.back canali.manint.del.aria canali.manint.show.aria cap.browser.close conv.cancel.title
conv.q.save disp.menu.aria draw.anal.copy draw.check.run draw.props.neutral.label feat.clear feat.mzf files.up.close header.newRun.title help.header.app
hint.chiudi ibk.leg.off inf.toMean inf.toSum lib.all.max lib.all.restore lib.avail.go lib.avail.load lib.copy lib.folder.browser
lib.folder.choose lib.folder.scan lib.pick lib.pickDir load.demo.button load.quota.first load.quota.retry load.space.restGo lst.add.importValid lst.userDelete masscal.csv
method.loadDam methwarn.hide msngrafo.file.close msngrafo.file.open m3d.sync normative.lib.download normative.lib.import panel.dl.title
settings.close side.close sub.off.aria tour.invite.yes tour.settings.do tour.settings.example unopen.names xic.remove.title
""".split())
# accessible names of menu entries (ctx.*.aria): as short as the visible label they stand for
MENU_ARIA_RE = re.compile(r"^ctx\..*\.aria$")
MENU_LABEL_RE = re.compile(r"""\b(?:label|name|menuLabel)\s*[:=(]\s*[^"'`\n]{0,50}?(?:I18N\.t|\bT|\bt)\(\s*["']([A-Za-z0-9_.]+)["']""")
MENU_ARTICLE_RE = re.compile(r"(?<![\w'’-])(the|this|that|these|those|a|an)(?![\w'’-])", re.I)
# key -> why a determiner is right there (the text is not a menu label, or a fixed section name shared with tabs)
MENU_ARTICLE_OK = {
    "cmd.idn.name": "section name, same text as the tab bn.i9.idn",
    "cmd.hdr.name": "section name, same text as the tab bn.i9.hdr",
    "cmd.lst.name": "section name, same text as the tab bn.i9.lst",
    "load.exp.why.name": "explains where a value came from, not a command",
    "msngrafo.str.ev.label": "describes an event in the MSn graph, not a command",
    "ctx.ask.sug.label": "heading of a suggestion list inside a dialog, not an entry",
    "ctx.spec.noPeak": "information row of the menu (a hint), not a command",
    "draw.anal.stick": "text of a table cell with a value, not a command",
    "draw.quick.label": "label of an input field, a sentence",
    "draw.sub.ev.label": "describes what the evidence shows, not a command",
    "draw.sub.source.cat": "name of a source in a dialog, not a command",
}


def menu_keys(cat: dict) -> set[str]:
    keys = {k for k in cat if MENU_KEY_RE.match(k)}
    for p in WEB.glob("*.js"):
        if p.name != "elements.js":
            keys |= set(MENU_LABEL_RE.findall(p.read_text(encoding="utf-8", errors="replace")))
    keys = {k for k in keys if not k.endswith((".aria", ".tip", ".title", ".prompt"))}   # sentences, not labels
    return (keys | BUTTON_KEYS | {k for k in cat if MENU_ARIA_RE.match(k)}) & set(cat)


def check_menu_labels(cat: dict, errs: list) -> None:
    for k in sorted(menu_keys(cat)):
        plain = re.sub(r"\{[^{}]*\}|<[^>]+>", " ", cat[k])
        m = MENU_ARTICLE_RE.search(plain)
        if m and k not in MENU_ARTICLE_OK and len(cat[k]) <= 80:
            errs.append(f"menu label with «{m.group(1)}»: {k}: «{cat[k][:60]}» (short imperative, no articles or demonstratives; or list the key in MENU_ARTICLE_OK with the reason)")
