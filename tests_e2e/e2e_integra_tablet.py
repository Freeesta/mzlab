"""«Integrate every peak shown» (the ▾ menu next to the automatic tool, integra-tutti.js) on touch tablets, landscape 1024x768 and portrait 768x1024, on the jagged 3200 QTRAP-like MRM file
(tools/synthetic_data_jagged.py: three touching peaks, two valleys): the menu opens by a tap and stays inside the viewport, each entry is a finger-sized target, a tap on «every peak shown» gives
the three adjacent records split at the valleys with no overlap, one undo removes them all, and the draft handles of a record stay inside the panel. Synthetic file only (INT-EDIT, #4951)."""
# covers: mzlab/web/integra-tutti.js, mzlab/web/integra-estremi.js, mzlab/web/lib_barra.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from lib_hr import load
sys.path.insert(0, str(ROOT / "tools")); sys.path.insert(0, str(ROOT / "tests"))
from synthetic_data_jagged import jagged_file
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e:
        import traceback; ln = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename.endswith("e2e_integra_tablet.py")][-1]
        steps.append((name, f"FAIL line {ln}: " + str(e).split("\n")[0][:240]))
D = HERE / "shots" / "integra_tablet_tmp"; D.mkdir(parents=True, exist_ok=True)
F = D / "J_MRM-jagged.mzML"
TRUTH = jagged_file(F)
M = "E.panels.find(p=>p.type==='mrm')"
WINS = f"(()=>{{const p={M};return p.ints.map(i=>[Math.min(i.a,i.b),Math.max(i.a,i.b)]).sort((u,v)=>u[0]-v[0])}})()"
FINGER = 32          # px: the smallest height of a menu entry a finger can hit (WCAG 2.5.8 asks 24 px, the tablet guide of mzLab 32)

r = Run(port=8987, wd="/tmp/wd_integra_tablet")
try:
    with sync_playwright() as p:
        for name, w, h in ((("landscape", 1024, 768), ("portrait", 768, 1024))):
            pg = r.page(p, touch=True, viewport={"width": w, "height": h})
            load(pg, [F], 4000, 1)
            open_kind(pg, "mrm"); ready(pg)
            wait_for_js(pg, f"(()=>{{const p={M};return !!(p&&p._a&&p._a.sr&&p._a.sr.length>=1)}})()")
            pg.evaluate(f"{M}.ints=[]")
            def panel_visible(): return pg.evaluate("(()=>{const e=document.querySelector('.pnl.mrm');if(!e)return false;const b=e.getBoundingClientRect();return b.width>200&&b.height>150&&document.elementFromPoint(b.left+b.width/2,b.top+b.height/2)?.closest('.pnl.mrm')!=null})()")
            if not panel_visible():                # portrait: the files drawer opens over the page; one tap on «Hide panels» gives the panel back
                def drawer():
                    pg.locator("#sb-toggle").tap(); wait_for_js(pg, "(()=>{const e=document.querySelector('.pnl.mrm');return !!e&&e.getBoundingClientRect().width>200})()", 10000)
                    assert panel_visible()
                step(f"{name}: a tap on «Hide panels» shows the panel the drawer covered", drawer)
            def menu():
                bar_loc(pg, ".pnl.mrm", "iall").tap()
                wait_for_js(pg, "!!document.querySelector('#ctx') && document.querySelector('#ctx').offsetHeight>0")
                items = pg.evaluate("[...document.querySelectorAll('#ctx button, #ctx [role=menuitem], #ctx .it')].map(e=>{const b=e.getBoundingClientRect();return [e.textContent.trim().slice(0,40),b.left,b.top,b.right,b.bottom]})")
                assert len(items) >= 3, items
                for t, l, tp, rt, bt in items:
                    assert l >= 0 and tp >= 0 and rt <= w and bt <= h, (name, t, l, tp, rt, bt)          # the menu is whole in the viewport
                    assert bt - tp >= FINGER, (name, t, bt - tp)
            step(f"{name}: the ▾ menu opens by a tap, whole in {w}x{h}, every entry a finger target", menu)
            def every():
                pg.locator("#ctx >> text=" + pg.evaluate("I18N.t('int.menu.all')")).first.tap()
                wait_for_js(pg, f"{M}.ints.length>0", timeout=30000)
                wait_for_js(pg, f"{M}.ints.every(i=>Number.isFinite(i.area))", timeout=30000)
                wn = pg.evaluate(WINS); tr = TRUTH["triple"]
                assert len(wn) == tr["expected"] == 3, wn
                for a, b in zip(wn, wn[1:]): assert a[1] <= b[0] + 1e-6, ("overlap", wn)          # adjacent, never overlapping
                for v in tr["valley"]: assert sum(x[0] - 1e-6 <= v <= x[1] + 1e-6 for x in wn) >= 1 and any(abs(x[1] - v) <= 0.0625 for x in wn), (v, wn)
            step(f"{name}: a tap on «every peak shown» gives the three adjacent peaks, split at the valleys", every)
            def handles():
                wait_for_js(pg, "document.querySelectorAll('.iep:not([hidden])').length>=0")
                pb = pg.evaluate("(()=>{const b=document.querySelector('.pnl.mrm').getBoundingClientRect();return [b.left,b.top,b.right,b.bottom]})()")
                for hd in pg.locator(".iep:not([hidden])").all():
                    b = hd.bounding_box(); assert b["x"] >= pb[0] - 1 and b["x"] + b["width"] <= pb[2] + 1 and b["height"] >= 24, (name, b, pb)
            step(f"{name}: any end handle shown stays in the panel and is at least 24 px", handles)
            def undo():
                pg.evaluate("HISTORY.undo()"); assert pg.evaluate(f"{M}.ints.length") == 0
                pg.evaluate("HISTORY.redo()"); assert pg.evaluate(f"{M}.ints.length") == 3
            step(f"{name}: one undo removes the three records, one redo restores them", undo)
            pg.screenshot(path=str(HERE / "shots" / f"integra_tablet_{name}.png"))
            pg.close()
        errs = [e for e in r.errs if "allow-same-origin" not in e[1]]
        steps.append(("no page errors", "ok" if not errs else "FAIL " + str(errs)[:240]))
finally:
    r.close(); r.report()
print("\nSTEPS"); [print(" ", s) for s in steps]
