"""Weight of the start-up scripts: the list `L` of mzlab/web/carica.js is fetched whole on every first visit, so no file in it
may grow past a cap and the total is capped too. The bytes counted are the ones served: the built site (and the app, which copies it)
ships every script shrunk by tools/js_min.py, so comments cost nothing. A bigger tool that is used rarely goes behind `loadScript(name)` (lazy)."""
import re
import sys
import warnings
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WEB = ROOT / "mzlab" / "web"
sys.path.insert(0, str(ROOT / "tools"))
import js_min  # noqa: E402

MAX_FILE = 75_000       # bytes served, uncompressed, one script of the list
MAX_TOTAL = 1_200_000   # bytes served, uncompressed, the whole list
GRACE = 0.05            # up to 5% over a cap is only a warning, like the other size limits (tools/controlla.py); the cap itself never goes up


def startup_files():
    src = (WEB / "carica.js").read_text(encoding="utf-8")
    body = re.search(r"var L = \[(.*?)\];", src, re.S).group(1)
    return [n[2:] if n.startswith("m:") else n for n in re.findall(r'"([^"]+)"', body)]


def served(name):
    return len(js_min.minify((WEB / name).read_text(encoding="utf-8")).encode())


def test_every_listed_script_exists():
    assert [n for n in startup_files() if not (WEB / n).is_file()] == []


def test_no_startup_script_is_too_big():
    sizes = {n: served(n) for n in startup_files()}
    for n, b in sizes.items():
        if MAX_FILE < b <= MAX_FILE * (1 + GRACE):
            warnings.warn(f"{n} is {b} bytes served (cap {MAX_FILE}, tolerated up to {int(MAX_FILE * (1 + GRACE))}): trim it in the next change")
    big = {n: b for n, b in sizes.items() if b > MAX_FILE * (1 + GRACE)}
    assert not big, f"start-up scripts over {MAX_FILE} bytes served by more than 5% (make them lazy with loadScript()): {big}"


def test_startup_total_is_capped():
    total = sum(served(n) for n in startup_files())
    if MAX_TOTAL < total <= MAX_TOTAL * (1 + GRACE):
        warnings.warn(f"start-up scripts weigh {total} bytes served (cap {MAX_TOTAL}, tolerated up to {int(MAX_TOTAL * (1 + GRACE))}): trim them in the next change")
    assert total <= MAX_TOTAL * (1 + GRACE), f"start-up scripts weigh {total} bytes served (cap {MAX_TOTAL}, 5% tolerated)"
