"""Disegno: extra Ctrl+Z with the focus outside the canvas raises no error box; the canvas menu is a keyboard menu and closes on a click or Esc inside the Ketcher frame."""
# covers: mzlab/web/disegno-menu.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:220]))
r = Run(port=8993, wd="/tmp/wd_disegno_menu")
try:
    with sync_playwright() as p:
        pg = r.page(p); pg.set_viewport_size({"width": 1440, "height": 900})
        pg.click("#nav [data-v=draw]")
        pg.wait_for_function("!!(window.TPDraw && TPDraw.ready())", timeout=60000)
        KJ = "document.querySelector('#kframe').contentWindow.ketcher"
        pg.evaluate(f"{KJ}.addFragment('CCO')"); wait_for_js(pg, f"!{KJ}.editor.struct().isBlank()")
        def undo():
            pg.evaluate("document.activeElement && document.activeElement.blur()")
            if pg.locator("#errbox").count(): pg.evaluate("document.getElementById('errbox').remove()")       # an earlier error (e.g. a wasm not built) must not hide this check
            for _ in range(3): pg.keyboard.press("Control+z")
            pg.evaluate("new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))"); assert pg.locator("#errbox").count() == 0, "error box: " + (pg.locator("#errbox").inner_text() if pg.locator("#errbox").count() else "")
        step("3x Ctrl+Z with the focus outside the canvas raise no error box", undo)
        pg.evaluate(f"{KJ}.addFragment('CCO')"); wait_for_js(pg, f"!{KJ}.editor.struct().isBlank()")
        OPEN = """(()=>{const d=document.querySelector('#kframe').contentDocument;d.body.dispatchEvent(new d.defaultView.MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:200,clientY:200}))})()"""
        def opened():
            for _ in range(20):                                          # one right click at a time: a newer one replaces the menu of an older one still filling
                pg.evaluate(OPEN)
                try: pg.wait_for_selector("#ctx:not([hidden]) div[role=menuitem]", timeout=3000); return
                except Exception: pass
            raise AssertionError("menu did not open")
        step("the menu opens with role=menu and menuitem rows", lambda: (opened(), pg.wait_for_selector("#ctx[role=menu]")))
        def click_closes():
            pg.evaluate("(()=>{const d=document.querySelector('#kframe').contentDocument;d.body.dispatchEvent(new d.defaultView.MouseEvent('mousedown',{bubbles:true}))})()")
            assert pg.locator("#ctx").is_hidden()
        step("a click inside the Ketcher frame closes it", click_closes)
        def esc_closes():
            opened()
            pg.evaluate("(()=>{const d=document.querySelector('#kframe').contentDocument;d.body.dispatchEvent(new d.defaultView.KeyboardEvent('keydown',{key:'Escape',bubbles:true}))})()")
            assert pg.locator("#ctx").is_hidden()
        step("Esc inside the Ketcher frame closes it", esc_closes)
        def keys():
            opened()
            # ArrowDown stays at the same level. Copy has its own nested, initially hidden menu items.
            rows = pg.locator("#ctx > div[role=menuitem]")
            rows.first.focus(); pg.keyboard.press("ArrowDown")
            assert rows.nth(1).is_visible() and rows.nth(1).evaluate("e => document.activeElement === e"), "arrow did not move"
            pg.keyboard.press("Escape"); assert pg.locator("#ctx").is_hidden()
        step("arrows move between items and Esc closes", keys)
        def more_button():
            fr = pg.frame_locator("#kframe"); b = fr.locator('#tp-bar button[data-tp=more]')
            b.wait_for(timeout=10000); assert b.get_attribute("aria-label"), "no label"
            for _ in range(10):                                          # the first click can land while the menu of the structure is still filling
                b.click()
                try: pg.wait_for_selector("#ctx:not([hidden]) div[role=menuitem]", timeout=3000); break
                except Exception: pass
            else: raise AssertionError("the more-actions button did not open the menu")
            pg.keyboard.press("Escape")
        step("a visible more-actions button opens the same menu", more_button)
finally:
    r.close()
r.report()
for s in steps: print(" ", s)
