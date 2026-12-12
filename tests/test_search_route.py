"""The search box answer (search/1, crates/mzlab-core/src/search_box.rs) keeps its own copies of two page lists, so the page, the app and
`mzlab-cli search` answer the same: the neutral-loss formulas of perdite.js and the XIC adducts of pannelli.js (elements::adducts)."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / "mzlab" / "web"


def test_the_losses_of_the_route_are_the_ones_of_the_panel():
    js = (WEB / "perdite.js").read_text(encoding="utf-8")
    page = re.findall(r'^\s*\{ f: "([^"]+)"', js[js.index("const LOSSES"):js.index("];", js.index("const LOSSES"))], re.M)
    rs = (ROOT / "crates/mzlab-core/src/search_box.rs").read_text(encoding="utf-8")
    block = rs[rs.index("pub const LOSSES"):]
    route = re.findall(r'"([A-Za-z0-9]+)"', block[block.index("= ["):block.index("];")])
    assert page and route == page


def test_the_xic_adducts_of_the_route_are_the_ones_of_the_xic_window():
    js = (WEB / "pannelli.js").read_text(encoding="utf-8")
    page = re.findall(r'"([^"]+)"', re.search(r"XIC_ADDUCTS = \[([^\]]*(?:\][^\]]*)*?)\];", js).group(1))
    rs = (ROOT / "crates/mzlab-core/src/elements.rs").read_text(encoding="utf-8")
    block = rs[rs.index("pub fn adducts()"):]
    route = re.findall(r'\("(\[[^"]+)",', block[:block.index("\n}\n")])
    assert page and route == page
