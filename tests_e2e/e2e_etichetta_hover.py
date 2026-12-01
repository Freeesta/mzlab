"""Area labels on overlaid traces (synthetic SIM .wiff of tools/wiff_sim.py, no laboratory data): only the selected integration is labelled; the hovered one
(pointer over its window on the chart, or over its row of the card «Manual integrations») is labelled too, in the colour of its trace, never over the other;
Shift+I integrates every channel at the cursor time (never forced), is listed in the shortcuts panel and is one undo step.
Needs the site and the .wasm (python3 tools/prepara_sito.py). Run from the repo root: python3 tests_e2e/e2e_etichetta_hover.py"""
# covers: mzlab/web/area-etichette.js, mzlab/web/azioni-tasti.js, mzlab/web/integrazioni-manuali.js, tools/wiff_sim.py
import json, subprocess, sys, os, tempfile
from pathlib import Path
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e)[:900]))

D = Path(tempfile.mkdtemp(prefix="etichetta_hover_"))
subprocess.run([sys.executable, str(ROOT / "tools" / "wiff_sim.py"), str(D)], check=True, capture_output=True)
TRUE = json.loads((D / "sim3.json").read_text())
PK = TRUE["picchi"]
throw = lambda m: (_ for _ in ()).throw(AssertionError(m))
need = lambda c, m: c or throw(m)
P = "E.panels.find(q => q.type === 'mrm' && q._a)"
LBLS = f"{P}._a.lbls.filter(l => l.int).map(l => l.int.id)"
INTEG = """([ion, a, b]) => { const p = E.panels.find(q => q.type === 'mrm' && q._a), s = p._a.sr.filter(x => x.k === p._a.sr[0].k)[ion]; addInt(p, s, a, b, false); return p.ints[p.ints.length - 1].id; }"""

r = Run(port=8877, wd="/tmp/wd_etichetta_hover")
try:
    with sync_playwright() as p:
        pg = r.page(p)
        stage(pg, [D / "sim3.wiff", D / "sim3.wiff.scan"]); pg.click("text=Load data"); ready(pg); wait_for_js(pg, "E.files.length >= 4", timeout=120000)
        open_first(pg)
        pg.click("#np-mrm"); wait_for_js(pg, "E.panels.some(p => p.type === 'mrm' && p._a)", timeout=60000)
        pg.evaluate("(() => { E.browse = false; E.files.forEach(f => { f.vis = true; }); const p = E.panels.find(q => q.type === 'mrm'); p.tr = ''; draw(p); })()")
        wait_for_js(pg, f"{P}._a.sr.length >= 4", timeout=60000)
        ids = [pg.evaluate(INTEG, [i, PK[1][i][0] - 0.15, PK[1][i][0] + 0.15]) for i in range(4)]
        def hover():
            pg.evaluate(f"(async () => {{ const p = {P}; p.isel = {ids[0]}; p.ihov = null; await draw(p); }})()")
            wait_for_js(pg, f"{LBLS}.length > 0 && {LBLS}.every(i => i === {ids[0]})", timeout=30000)
            need(pg.evaluate(LBLS) and set(pg.evaluate(LBLS)) == {ids[0]}, ("only the selected one is labelled", pg.evaluate(LBLS)))
            b = pg.evaluate(f"(() => {{ const p = {P}, r = p.cv.getBoundingClientRect(), i = p.ints.find(x => x.id === {ids[1]}), s = p._a.sr.find(q => q.key === i.key); return [r.x + p._a.X((i.a + i.b) / 2), r.y + p._a.Y(p._a.U(s, s.ys[nearIdx(s.x, (i.a + i.b) / 2)])) + 8]; }})()")
            pg.mouse.move(b[0] - 20, b[1]); pg.mouse.move(*b, steps=3)
            wait_for_js(pg, f"{P}.ihov === {ids[1]} && {LBLS}.includes({ids[1]})", timeout=30000)
            lb = pg.evaluate(f"{P}._a.lbls.filter(l => l.int).map(l => [l.int.id, l.x, l.y, l.w, l.h])")
            need({x[0] for x in lb} == {ids[0], ids[1]}, ("the selected and the hovered one", lb))
            need(not any(a[1] < c[1] + c[3] and c[1] < a[1] + a[3] and a[2] < c[2] + c[4] and c[2] < a[2] + a[4] for i, a in enumerate(lb) for c in lb[i + 1:]), ("labels overlap", lb))
            pg.mouse.move(2, 2); wait_for_js(pg, f"{P}.ihov == null && {LBLS}.every(i => i === {ids[0]})", timeout=30000)
        step("the hovered integration is labelled after the selected one, none over another; leaving the chart takes it away", hover)
        def row():
            pg.hover(f"#manint tbody tr[data-go] >> nth=2")
            wait_for_js(pg, f"{P}.ihov != null && {P}.ihov !== {ids[0]} && {LBLS}.includes({P}.ihov)", timeout=30000)
            pg.hover("body", position={"x": 2, "y": 2}); wait_for_js(pg, f"{P}.ihov == null", timeout=30000)
        step("the pointer over a table row labels its integration", row)
        def key():
            n0 = pg.evaluate(f"{P}.ints.length"); pg.evaluate(f"(() => {{ const p = {P}; p.ints.length = 0; p.isel = null; p.cur = {PK[1][0][0]}; draw(p); p.cv.focus(); }})()")
            wait_for_js(pg, f"{P}.ints.length === 0", timeout=30000)
            b = pg.evaluate(f"(() => {{ const r = {P}.cv.getBoundingClientRect(); return [r.x + {P}._a.X({PK[1][0][0]}), r.y + M.t + 60]; }})()"); pg.mouse.move(*b); frames(pg, 2)
            pg.keyboard.press("Shift+I")
            wait_for_js(pg, f"{P}.ints.length >= 1", timeout=60000)
            need(pg.evaluate(f"{P}.ints.every(i => !(i.click && i.click.forced))"), "never forced")
            pg.keyboard.press("Control+z"); wait_for_js(pg, f"{P}.ints.length === 0", timeout=30000)
        step("Shift+I integrates the channels at the cursor time in one undo step", key)
        def listed():
            pg.keyboard.press("?"); wait_for_js(pg, "!!document.querySelector('#scorc[open]')", timeout=30000)
            need(pg.evaluate("[...document.querySelectorAll('#scorc li')].some(l => l.textContent.includes(I18N.t('int.menu.atrt')))"), "listed in the shortcuts panel")
            pg.keyboard.press("Escape")
        step("the shortcut is in the keyboard help", listed)
        step("no page error", lambda: (lambda e: e and throw(e))([x for x in r.errs if x[0] == "pageerror"]))
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300]))
    try: r.close()
    except Exception: pass
for n, s in steps: print(s.split(" ")[0].upper(), n, s if s != "ok" else "")
r.report()
