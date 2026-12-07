"""Flow is dormant in the normal interface: no tab, no download of the tools package, no route to #/flow; the switch
(?flow=1 / mzlab.dev.flow = 1) brings it all back and ?flow=0 wins over the stored switch. The CLI is not part of this page."""
# covers: mzlab/web/tpmine-loader.js, mzlab/web/features.js
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e:
        import traceback; ln = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename.endswith("e2e_flow_nascosto.py")][-1]
        steps.append((name, f"FAIL line {ln}: " + str(e).split("\n")[0][:300]))

TABS = "[...document.querySelectorAll('#nav button')].map(b => b.dataset.v)"

def visit(pg, port, path, reqs):
    reqs.clear(); pg.goto(f"http://127.0.0.1:{port}/{path}")
    wait_for_js(pg, "window.qqReady === true", 60000)
    pg.evaluate("new Promise(r => requestIdleCallback(() => r(1), { timeout: 4000 }))")          # the package would start at this idle moment

r = Run(port=8964, wd="/tmp/wd_flow_nascosto")
try:
    with sync_playwright() as p:
        pg = r.page(p, flow_hidden=True)
        reqs = []; pg.on("request", lambda q: reqs.append(q.url))

        def spento():
            visit(pg, r.port, "", reqs)
            assert pg.evaluate(TABS) == ["data", "draw"], pg.evaluate(TABS)
            assert pg.evaluate("window.MZLAB_FLOW") is False and pg.evaluate("FEATURES.flow") is False
            assert pg.evaluate("typeof window.QTOOLS") == "undefined" or not pg.evaluate("QTOOLS.list().length")
            assert not [u for u in reqs if "mzfinder/" in u and not u.endswith("tpmine-loader.js")], [u for u in reqs if "mzfinder/" in u][:3]
        step("off (default): no Flow tab, no tools package downloaded", spento)

        def indirizzo():
            visit(pg, r.port, "#/flow", reqs)
            assert pg.evaluate("S.view") == "data" and pg.evaluate("!document.querySelector('#v-flow')")
        step("off: the address #/flow stays on Data", indirizzo)

        def acceso():
            visit(pg, r.port, "?flow=1", reqs)
            assert pg.evaluate(TABS) == ["data", "draw", "flow"], pg.evaluate(TABS)
            wait_for_js(pg, "!!window.FEATURES && FEATURES.flow === true", 20000)
            wait_for_js(pg, "performance.getEntriesByType('resource').some(e => e.name.includes('mzfinder/'))", 60000)
        step("?flow=1: the tab and the package are back", acceso)
        r.close()

        r = Run(port=8965, wd="/tmp/wd_flow_nascosto2"); pg = r.page(p)          # the test default: the stored switch is on
        reqs = []; pg.on("request", lambda q: reqs.append(q.url))
        def memorizzato():
            visit(pg, r.port, "", reqs)
            assert pg.evaluate(TABS) == ["data", "draw", "flow"], pg.evaluate(TABS)
            visit(pg, r.port, "?flow=0", reqs)
            assert pg.evaluate(TABS) == ["data", "draw"] and not [u for u in reqs if "mzfinder/" in u and not u.endswith("tpmine-loader.js")]
        step("stored switch on: the tab shows; ?flow=0 turns it off again", memorizzato)

        def pulita():
            bad = [e for e in r.errs if e[0] in ("pageerror", "console.error")]
            assert not bad, bad
        step("no errors in the console", pulita)
        r.close()
except Exception as e:
    steps.append(("setup", "FAIL " + str(e)[:400]))
    try: r.close()
    except Exception: pass
for n, v in steps: print(v.split(" ")[0].upper(), n, v if v != "ok" else "")
sys.exit(1 if any(v != "ok" for n, v in steps) else 0)
