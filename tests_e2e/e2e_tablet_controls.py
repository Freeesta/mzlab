"""Fields and controls on a tablet (emulated iPad, touch, coarse pointer, portrait and landscape). Safari on iPad and iPhone zooms the page when a field under
16 px gets the focus and leaves it zoomed, so on a touch screen every visible text field and list of the Data view (toolbar, panel headers, the Files, Adducts &
losses, Lists and Statistics tabs of the side panel), of Settings and of Flow is at least 16 px. A finger needs room: the buttons, section heads and fields of
the Statistics tab, of Settings and of the Drawing cards are at least 40 px tall, the × of the windows (periodic table, method) 44x44 and their section heads
40 px. With a mouse the fields and buttons keep their own size.
Run from the repo root: python3 tests_e2e/e2e_tablet_controls.py"""
# covers: mzlab/web/app.css, mzlab/web/impostazioni-comp.css
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
EX = ROOT / "mzlab" / "web" / "esempi"
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:600]))
SKIP_TOUR = "try{localStorage.setItem('mzlab.tour.lr',JSON.stringify({state:'skipped'}));localStorage.setItem('mzlab.bar.hint','1');localStorage.setItem('mzlab.panels.side_by_side.hint','1');sessionStorage.setItem('mzlab.coiReload','1');}catch(_){}"
# visible text fields and lists whose text is under 16 px: [name, size]
SMALL = """() => [...document.querySelectorAll('input,select,textarea')].filter(e => !/^(checkbox|radio|range|color|file|button|submit|reset|image|hidden)$/.test(e.type)
  && e.getClientRects().length && getComputedStyle(e).visibility !== 'hidden' && !e.closest('[hidden],[inert]'))
  .map(e => [e.id || e.getAttribute('aria-label') || e.name || e.tagName, parseFloat(getComputedStyle(e).fontSize)]).filter(([, f]) => f < 16)"""
# visible controls under `sel` shorter than `h` px: [name, height]
LOW = """([sel, h]) => [...document.querySelectorAll(sel)].filter(e => e.getClientRects().length && getComputedStyle(e).visibility !== 'hidden' && !e.closest('[hidden],[inert]'))
  .map(e => [e.id || e.getAttribute('aria-label') || e.textContent.trim().slice(0, 30), Math.round(e.getBoundingClientRect().height)]).filter(([, v]) => v < h)"""
CTRL = ":is(button,summary,select,input:not([type=checkbox],[type=radio],[type=hidden]))"
r = Run(port=8874, wd="/tmp/wd_tablet_controls")
try:
    from playwright.sync_api import sync_playwright
    with sync_playwright() as p:
        b = p.chromium.launch(); r.b = b
        for name, w, h in (("iPad portrait", 820, 1180), ("iPad landscape", 1366, 1024)):
            c = b.new_context(viewport={"width": w, "height": h}, has_touch=True, is_mobile=True, reduced_motion="reduce"); c.add_init_script(SKIP_TOUR)
            pg = c.new_page(); pg.on("pageerror", lambda e: r.errs.append(("pageerror", str(e))))
            pg.goto(f"http://127.0.0.1:{r.port}/"); ready(pg)
            def data(pg=pg):
                with pg.expect_file_chooser() as fc: pg.evaluate("document.getElementById('pick').click()")
                fc.value.set_files([str(EX / "HRMS-0min.mzML"), str(EX / "HRMS-10min.mzML")])
                wait_for_js(pg, "typeof E !== 'undefined' && E.files.filter(f => !f.gone).length >= 2", 120000)
                if pg.locator("#opbtn").is_visible(): pg.tap("#opbtn")
                wait_for_js(pg, "E.panels.length > 0", 60000); ready(pg)
                bad = {"view": pg.evaluate(SMALL)}
                for tab in ("file", "addloss", "lists", "stat"):
                    drawer(pg, tab); bad[tab] = pg.evaluate(SMALL)
                low = pg.evaluate(LOW, [f"#sb-panel-stat {CTRL}", 40])
                close_side(pg); ready(pg)
                bad = {k: v for k, v in bad.items() if v}
                assert not bad, f"fields under 16 px: {bad}"
                assert not low, f"Statistics controls under 40 px: {low}"
            step(f"{name}: the fields of the Data view and its side panel are 16 px, the Statistics controls 40 px tall", data)
            def windows(pg=pg):
                pg.evaluate("document.getElementById('np-pt').click()"); wait_for_js(pg, "document.getElementById('refdlg').open")
                x = pg.evaluate("(() => { const r = document.getElementById('refx').getBoundingClientRect(); return [r.width, r.height]; })()"); pg.tap("#refx")
                pg.evaluate("document.getElementById('np-method').click()"); wait_for_js(pg, "document.getElementById('bigdlg').open")
                low = pg.evaluate(LOW, ["#bigdlg details>summary", 40]); pg.tap("#bigx")
                assert min(x) >= 44, f"the × of the periodic table is {x}"
                assert not low, f"section heads of the method window under 40 px: {low}"
            step(f"{name}: the × of the windows is 44 px, their section heads 40 px", windows)
            def settings(pg=pg):
                pg.tap("#np-set"); wait_for_js(pg, "!!document.querySelector('#uipset')")
                bad = pg.evaluate(SMALL); low = pg.evaluate(LOW, ["#uipset .imp-fld :is(select,input[type=number],button), #uipset .imp-acts button, #uip-reset", 40]); pg.keyboard.press("Escape")
                assert not bad, f"fields under 16 px in Settings: {bad}"
                assert not low, f"Settings controls under 40 px: {low}"
            step(f"{name}: the fields of Settings are 16 px, its buttons 40 px tall", settings)
            def draw(pg=pg):
                pg.tap('#nav button[data-v="draw"]'); wait_for_js(pg, "!!document.querySelector('#v-draw .bar button') && document.querySelector('#v-draw .bar button').getClientRects().length > 0", 60000)
                low = pg.evaluate(LOW, ["#sb-toggle, #v-draw .bar button", 40])
                assert not low, f"Drawing buttons under 40 px: {low}"
            step(f"{name}: the buttons of the Drawing cards are 40 px tall", draw)
            def flow(pg=pg):
                pg.tap('#nav button[data-v="flow"]'); wait_for_js(pg, "document.querySelectorAll('.fl-insp .fl-form select, .fl-insp .fl-form input').length >= 3", 60000)
                bad = pg.evaluate(SMALL)
                assert not bad, f"fields under 16 px in Flow: {bad}"
            step(f"{name}: the fields of the Flow step form are 16 px", flow)
            c.close()
        def mouse():
            c = b.new_context(viewport={"width": 1400, "height": 1000}, reduced_motion="reduce"); c.add_init_script(SKIP_TOUR)
            pg = c.new_page(); pg.goto(f"http://127.0.0.1:{r.port}/"); ready(pg)
            fs = pg.evaluate("parseFloat(getComputedStyle(document.getElementById('fsel')).fontSize)")
            assert fs < 16, f"with a mouse the file field grew to {fs} px"
            pg.click('#nav button[data-v="draw"]'); wait_for_js(pg, "!!document.getElementById('ex-open')", 60000)
            hh = pg.evaluate("document.getElementById('ex-open').getBoundingClientRect().height")
            assert hh < 40, f"with a mouse the PNG button grew to {hh} px"
            c.close()
        step("mouse: the fields and buttons keep their own size", mouse)
        b.close()
finally:
    r.srv.terminate()
print("STEPS"); [print(" ", s) for s in steps]; print("page errors:", r.errs)
sys.exit(1 if r.errs or any(s[1] != "ok" for s in steps) else 0)
