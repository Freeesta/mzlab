# e2e_barra_fit: the toolbar fits at six widths (nothing overflows, the labels step down as the room shrinks), fit() forces few layouts, and Ctrl+B still toggles the drawer
# covers: mzlab/web/barra.js
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:300]))
WIDTHS = (320, 480, 768, 1024, 1366, 1920)
r = Run(port=8842, wd="/tmp/wd_barrafit")
try:
    with sync_playwright() as p:
        pg = r.page(p)
        pg.set_input_files("#pick", [mz("B_FullMass-t0")])
        frames(pg, 3); pg.click("text=Load data"); ready(pg)
        cdp = pg.context.new_cdp_session(pg); cdp.send("Performance.enable")
        layouts = lambda: next(m["value"] for m in cdp.send("Performance.getMetrics")["metrics"] if m["name"] == "LayoutCount")
        res = {}
        def fits():
            for w in WIDTHS:
                pg.set_viewport_size({"width": w, "height": 900}); frames(pg, 3); pg.evaluate("BARRA.fit()")
                a = layouts(); pg.evaluate("BARRA.fit()"); n = layouts() - a
                over = pg.evaluate("(()=>{const b=document.querySelector('#stbar');return b.scrollWidth-b.clientWidth})()")
                res[w] = (pg.evaluate("BARRA.labelLevel"), n)
                assert over <= 0, (w, "overflow", over)
                assert n <= 12, (w, "layouts", n)               # the loop is one layout per step (3 label levels + at most 9 dropped groups)
        step("six widths: no overflow, bounded layouts", fits)
        def steps_down():
            order = ["all", "main", "none"]
            lv = [order.index(res[w][0]) for w in WIDTHS]
            assert lv == sorted(lv, reverse=True), res          # wider bar never has less text than a narrower one
        step("label level never grows as the bar narrows", steps_down)
        def keyboard():
            # Compare the keyboard path with the visual order, including after a command leaves the bar and returns.
            gear = pg.locator("#np-set")
            stops = pg.locator('#stbar button[tabindex="0"]:visible')
            for w, h in ((1440, 900), (500, 800), (820, 1180), (1180, 820), (1280, 900)):
                pg.set_viewport_size({"width": w, "height": h}); frames(pg, 3)
                ids = pg.locator("#stbar button:visible").evaluate_all("""bs => bs
                    .sort((a, b) => a.getBoundingClientRect().left - b.getBoundingClientRect().left)
                    .map(b => b.dataset.cmd)""")
                assert ids == (["file", "search"] if w == 500 else ["file", "addloss", "lists", "ptable", "search"]), (w, ids)
                assert gear.locator("svg").is_visible() and not gear.inner_text().strip() and gear.get_attribute("aria-label") == "Settings", w
                pg.keyboard.press("Alt+0")
                for i, cmd in enumerate(ids):
                    pg.keyboard.press("ArrowRight" if i else "Home")
                    focused = stops.evaluate_all("bs => bs.map(b => b === document.activeElement && b.dataset.cmd)")
                    assert focused == [cmd], (w, cmd, focused)
                if w == 500:
                    pg.keyboard.press("Enter"); pg.wait_for_selector("#pal-in:focus")
                    pg.keyboard.press("Escape"); pg.wait_for_selector("#tb-search:focus")
                    pg.keyboard.press("Enter"); pg.wait_for_selector("#pal-in:focus")
                    pg.keyboard.press("ArrowUp")
                    assert pg.inner_text('#pal-l [aria-selected=true] .pal-t') == "Periodic table"
                    pg.keyboard.press("Enter")
                    pg.wait_for_selector("#refdlg[open]")
                    pg.keyboard.press("Escape")
        step("fixed visual and keyboard order, icon-only settings, Search restores focus and opens a dropped tool", keyboard)
        def ctrlb():
            pg.set_viewport_size({"width": 1440, "height": 900}); frames(pg, 3)
            before = pg.evaluate("BARRA.isOpen()")
            pg.keyboard.press("Control+b"); frames(pg, 3)
            assert pg.evaluate("BARRA.isOpen()") != before, "Ctrl+B did not toggle the drawer"
        step("Ctrl+B toggles the drawer (merged keydown handler)", ctrlb)
finally:
    r.close(); r.report()
print("\nSTEPS"); [print(" ", s) for s in steps]
