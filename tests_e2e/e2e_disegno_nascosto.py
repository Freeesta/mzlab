"""Drawing: Ketcher starts when it is asked for from another page (the Draw page stays hidden), as the infusion graph and the checks do.
A lazy frame inside a hidden page never loads in Chromium: the frame must not carry `loading="lazy"` once it is started."""
# covers: mzlab/web/draw.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
r = Run(port=8959, wd="/tmp/wd_dnascosto")
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e)[:400]))
try:
    with sync_playwright() as p:
        pg = r.page(p, service_workers="block"); pg.set_viewport_size({"width": 1300, "height": 900})
        def from_data():
            assert pg.evaluate("document.getElementById('v-draw').offsetParent === null"), "the Draw page is shown at the start"
            assert pg.evaluate("TPDraw.load('CCO')") is not None
            wait_for_js(pg, "!!(window.TPDraw && TPDraw.ready())", timeout=60000)
            assert pg.evaluate("document.getElementById('v-draw').offsetParent === null"), "the Draw page was opened by the call"
            assert pg.evaluate("document.getElementById('kframe').hasAttribute('loading')") is False, "the frame is still lazy"
            assert pg.evaluate("TPDraw.smiles()") in ("CCO", "OCC", "C(C)O"), pg.evaluate("TPDraw.smiles()")
        step("1 a structure is loaded from the Data page without opening Draw first", from_data)
finally:
    r.close()
for s in steps: print(" ", s)
bad = [s for s in steps if s[1] != "ok"]
print("FAIL" if bad else "OK")
sys.exit(1 if bad else 0)
