# e2e_chiudi_fuori: a click on the dark backdrop closes a modal dialog (periodic table, askdlg), like Esc; a drag that ends outside, a `data-keep` dialog and a dialog with typed text stay
# covers: mzlab/web/azioni-esc.js, mzlab/web/tables.js
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:300]))
r = Run(port=8851, wd="/tmp/wd_chiudi_fuori")
try:
    with sync_playwright() as p:
        pg = r.page(p)
        pg.wait_for_selector("#np-pt", state="visible")
        OPEN = "Q('#refdlg').open"
        def open_pt(): pg.click("#np-pt"); wait_for_js(pg, OPEN); pg.wait_for_selector("#refdlg .pt-c", state="visible")
        def away(): pg.mouse.click(4, 4)          # the corner of the window: on the backdrop, outside the box
        def closes():
            open_pt(); away(); wait_for_js(pg, "!" + OPEN)
        step("click outside closes the periodic table", closes)
        def inside():
            open_pt(); pg.click("#refdlg .pt-c"); pg.click("#refdlg h3", force=True); assert pg.evaluate(OPEN), "a click inside must not close it"
        step("click inside keeps it open", inside)
        def drag():
            b = pg.locator("#refdlg h3").bounding_box(); pg.mouse.move(b["x"] + 2, b["y"] + 2); pg.mouse.down(); pg.mouse.move(4, 4); pg.mouse.up()
            pg.wait_for_timeout(200); assert pg.evaluate(OPEN), "a press inside released outside must not close it"
        step("press inside, release outside keeps it open", drag)
        def esc(): pg.keyboard.press("Escape"); wait_for_js(pg, "!" + OPEN)
        step("Esc still closes it", esc)
        def keep():
            open_pt(); pg.evaluate("Q('#refdlg').setAttribute('data-keep', '')"); away(); pg.wait_for_timeout(200)
            assert pg.evaluate(OPEN), "data-keep dialogs ignore the click outside"; pg.evaluate("Q('#refdlg').removeAttribute('data-keep')"); pg.keyboard.press("Escape")
        step("data-keep dialog stays", keep)
        def typed():          # a dialog with text typed in keeps it: the question box answers «no» when closed empty, stays when edited
            pg.evaluate("(() => { const d = document.createElement('dialog'); d.id = 'tst'; d.innerHTML = '<input id=\"tin\"><button>x</button>'; document.body.append(d); d.showModal(); })()")
            away(); wait_for_js(pg, "!Q('#tst').open")          # untouched: closes
            pg.evaluate("Q('#tst').showModal()"); pg.fill("#tin", "abc"); away(); pg.wait_for_timeout(200)
            assert pg.evaluate("Q('#tst').open"), "typed text must not be lost by a stray click"
        step("dialog with typed text stays", typed)
finally:
    r.close(); r.report()
print("\nSTEPS"); [print(" ", s) for s in steps]
sys.exit(1 if any(v != "ok" for _, v in steps) else 0)
