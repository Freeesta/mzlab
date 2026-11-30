"""Panel numbers and link chips: one «#n» style everywhere, a chip click reveals and flashes its target panel for about 0.5 s without moving any panel."""
# covers: mzlab/web/pannelli.js, mzlab/web/app.css, mzlab/web/arrange.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from lib_hr import ds, load
import numpy as np
from pathlib import Path
D = HERE / "shots" / "panel_pulse_tmp"; D.mkdir(parents=True, exist_ok=True)
for t in (0, 60): ds.full_scan(D / f"B_FullMass-t{t}.mzML", t, np.random.default_rng(2026 + t))
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:240]))
r = Run(port=8897, wd="/tmp/wd97")
try:
    with sync_playwright() as p:
        pg = r.page(p); pg.set_viewport_size({"width": 1200, "height": 560})
        pg.set_input_files("#pick", [str(D / "B_FullMass-t0.mzML"), str(D / "B_FullMass-t60.mzML")])
        pg.click("text=Load data"); ready(pg)
        pg.evaluate("(()=>{const c=E.panels.find(p=>p.type==='chrom');newSpec(c,5,5.2,E.cur)})()"); ready(pg)
        pg.wait_for_selector(".pnl.chrom .ppair.go")
        def style():
            assert pg.locator(".arrange-grip").first.inner_text().strip() == "", "no dots in the header"
            nums = pg.evaluate("[...document.querySelectorAll('.pnl .pnum')].map(e => e.textContent)"); assert all(n.startswith("#") for n in nums), nums
            chip = pg.locator(".pnl.chrom .ppair.go").first; n = chip.locator(".pn").inner_text()
            tgt = pg.evaluate("(()=>{const q=E.panels.find(p=>p.type==='spec');return q.el.querySelector('.pnum').textContent})()")
            assert n == tgt, (n, tgt)
            assert pg.evaluate("(()=>{const a=getComputedStyle(document.querySelector('.pnl .pnum')),b=getComputedStyle(document.querySelector('.ppair .pn'));return a.color===b.color&&a.fontWeight===b.fontWeight})()")
        step("number style: header, chip and target agree, no grip glyph", style)
        def pulse():
            ys = pg.evaluate("E.panels.map(p => [p.id, p.x, p.y])")
            pg.evaluate("window.scrollTo(0, 0)")
            pg.locator(".pnl.chrom .ppair.go").first.click()
            wait_for_js(pg, "!!document.querySelector('.pnl.spec.pn-hit')")
            wait_for_js(pg, "!document.querySelector('.pnl.pn-hit')", 2000)
            assert pg.evaluate("E.panels.map(p => [p.id, p.x, p.y])") == ys, "no panel moved"
        step("chip click flashes the target for 0.5 s and moves nothing", pulse)
        def reduced():
            pg.emulate_media(reduced_motion="reduce")
            pg.locator(".pnl.chrom .ppair.go").first.click()
            wait_for_js(pg, "!!document.querySelector('.pnl.spec.pn-hit')")
            assert pg.evaluate("getComputedStyle(document.querySelector('.pnl.spec.pn-hit')).animationName") == "none"
        step("reduced motion: no animation, a static outline", reduced)
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300])); r.close()
for nme, st in steps: print(("OK   " if st == "ok" else "FAIL ") + nme + ("" if st == "ok" else "  " + st))
r.report()
sys.exit(0 if all(s == "ok" for _, s in steps) else 1)
