"""Target list review (issue #5718): a CSV dropped on the Known contaminants panel is checked by the engine (RT unit, polarity, adduct, charge, row ids), the rows are
walked with the arrow keys, A / U / R set a reversible decision (kept apart from any confidence level), the decisions are saved on this device and the exported CSV loads back.
A quick run of arrow presses ends on the last row only: no XIC of the rows passed over is left. Synthetic targets only.
Needs the built site (python3 tools/build_site.py). Run from the repo root: python3 tests_e2e/e2e_target_review.py"""
# covers: mzlab/web/target-review
import sys, os, pathlib; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:240]))
CSV = ("id,name,formula,rt (min),polarity,adduct\n"
       "T1,Alpha,C8H10N4O2,2.5,+,[M+H]+\n"
       "T2,Beta,C8H14ClN5,180,+,\n"
       "T3,Gamma,C6H6O,5,-,[M+H]+\n"
       "T4,Delta,C6H12O6,1.2,-,\n"
       "T5,Epsilon,C6H6,300,+,\n"
       "T6,Zeta,C9H8O4,4.4,+,\n")
r = Run(port=8830 + 140, wd="/tmp/wd_target_review")
wd = pathlib.Path("/tmp/wd_target_review"); wd.mkdir(exist_ok=True)
src = wd / "targets.csv"; src.write_text(CSV)
rows = "dialog[open] tbody tr"
cells = lambda pg: pg.evaluate("[...document.querySelectorAll('dialog[open] tbody tr')].map(t => [...t.children].map(c => c.textContent))")
try:
    with sync_playwright() as p:
        pg = r.page(p)
        def open_review():
            pg.evaluate("LISTE.openTargetScreening({})"); pg.wait_for_selector("#lst-review-btn", timeout=15000)
            pg.set_input_files("#lst-review-file", str(src)); pg.wait_for_selector(rows, timeout=20000)
        step("the CSV opens in the review window", open_review)
        def checked():
            t = cells(pg); assert [x[0] for x in t] == ["T1", "T2", "T4", "T6"], t
            assert t[0][2] == "195.0876" and t[2][4] == "−" and t[2][5] == "[M-H]-", t       # derived after the checks, [M-H]- for a negative row
            assert pg.locator("dialog[open] details[data-bad] li").count() == 2, "the two wrong rows are listed"
            txt = pg.evaluate("document.querySelector('dialog[open] details[data-bad]').textContent"); assert "T3" in txt and "T5" in txt and "Line 4" in txt, txt
        step("rows are checked before m/z is derived and wrong rows are listed with their id", checked)
        pg.evaluate("window.__xic = []; window.xicDirect = (mz) => { window.__xic.push(mz); return null; }")
        def keys():
            pg.focus(rows + ":first-child"); pg.keyboard.press("ArrowDown"); pg.keyboard.press("a")
            assert cells(pg)[1][6] == "Accepted", cells(pg)
            pg.keyboard.press("a"); assert cells(pg)[1][6] == "–", "the same key takes the call back"
            pg.keyboard.press("u"); pg.keyboard.press("ArrowDown"); pg.keyboard.press("r")
            assert [c[6] for c in cells(pg)] == ["–", "Uncertain", "Rejected", "–"], cells(pg)
            pg.keyboard.press("Control+z"); assert cells(pg)[2][6] == "–", "undo"
            pg.keyboard.press("r")
        step("arrows move, A / U / R decide, the same key and Ctrl+Z take it back", keys)
        def stale():
            pg.evaluate("window.__xic.length = 0")
            for _ in range(3): pg.keyboard.press("ArrowUp")
            for _ in range(3): pg.keyboard.press("ArrowDown")
            pg.wait_for_timeout(700)
            got = pg.evaluate("window.__xic"); assert len(got) == 1 and abs(got[0] - 181.04954) < 1e-3, got       # one XIC, the one of the last row
        step("fast navigation draws only the row it stops on", stale)
        def saved():
            pg.click("dialog[open] [data-close]"); pg.evaluate("document.querySelectorAll('dialog[open]').forEach(d => d.close())")
            pg.evaluate("LISTE.openTargetScreening({})"); pg.wait_for_selector("#lst-review-btn", timeout=15000)
            pg.set_input_files("#lst-review-file", str(src)); pg.wait_for_selector(rows, timeout=20000)
            d = [c[6] for c in cells(pg)]; assert d == ["–", "Uncertain", "Rejected", "–"], d
        step("decisions are saved on this device and come back", saved)
        def roundtrip():
            with pg.expect_download() as dl: pg.click("dialog[open] [data-export]")
            out = wd / "export.csv"; dl.value.save_as(str(out)); t = out.read_text()
            assert t.startswith("# mzlab target-review/1") and "T2,Beta" in t and ",uncertain," in t, t
            pg.evaluate("Object.keys(localStorage).filter(k => k.includes('target.review')).forEach(k => localStorage.removeItem(k))"); pg.evaluate("document.querySelectorAll('dialog[open]').forEach(d => d.close())")
            pg.evaluate("LISTE.openTargetScreening({})"); pg.wait_for_selector("#lst-review-btn", timeout=15000)
            pg.set_input_files("#lst-review-file", str(out)); pg.wait_for_selector(rows, timeout=20000)
            d = [c[6] for c in cells(pg)]; assert d == ["–", "Uncertain", "Rejected", "–"], d
            assert [c[0] for c in cells(pg)] == ["T1", "T2", "T4", "T6"], cells(pg)
        step("the exported table loads back with ids and decisions", roundtrip)
        def fits():
            pg.evaluate("document.querySelectorAll('dialog[open]').forEach(d => d.close())")
            pg.evaluate("LISTE.openTargetScreening({})"); pg.wait_for_selector("#lst-review-btn", timeout=15000)
            pg.set_input_files("#lst-review-file", str(src)); pg.wait_for_selector(rows, timeout=20000)
            for w, h in ((1280, 800), (1440, 900), (1024, 768), (768, 1024)):     # desktop, tablet landscape and portrait
                pg.set_viewport_size({"width": w, "height": h}); pg.wait_for_timeout(150)
                box = pg.evaluate("(() => { const d = document.querySelector('dialog[open]:has(tbody)'), b = d.getBoundingClientRect(); return [b.left, b.top, b.right, b.bottom, d.scrollWidth - d.clientWidth]; })()")
                assert box[0] >= 0 and box[2] <= w and box[3] <= h and box[4] <= 0, (w, h, box)
                pg.screenshot(path="/tmp/review-%d.png" % w)
        step("the window fits desktop and tablet sizes without sideways scroll", fits)
finally:
    r.close()
for s in steps: print("  ", s)
r.report()
