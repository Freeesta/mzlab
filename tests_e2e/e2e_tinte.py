# e2e_tinte: the Tint of the settings (Slate, Paper, Sage, Lavender, Sky) colours the light theme at once and after a reload (first paint included),
# is one undoable action, leaves the dark theme alone, and «Restore defaults» brings Slate back; a first visit opens in Light even on a dark system
# covers: mzlab/web/settings.js, mzlab/web/impostazioni-comp.js, mzlab/web/app.css, mzlab/web/index.html
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + repr(e)[:300]))
BG = "getComputedStyle(document.documentElement).getPropertyValue('--bg').trim()"
r = Run(port=8897, wd="/tmp/wd_tinte")
try:
    with sync_playwright() as p:
        pg = r.page(p)
        wait_for_js(pg, "typeof uipOpen === 'function'")
        def default_day():
            assert pg.evaluate(BG) == "#f7f7f5" and not pg.evaluate("document.documentElement.hasAttribute('data-tone')")
        step("the default is Slate", default_day)
        def default_light_on_dark_system():
            # the owner's choice (9 Dec 2026): site and app open in Light even when the system is dark; System and Dark stay in the settings
            pg2 = r.b.new_page(color_scheme="dark")
            pg2.add_init_script("try{localStorage.removeItem('mzlab.prefs');localStorage.setItem('mzlab.tour.lr',JSON.stringify({state:'skipped'}))}catch(_){}")      # lib.py seeds «auto» on a dark context: a first visit has nothing stored
            pg2.goto(f"http://127.0.0.1:{r.port}/"); wait_for_js(pg2, "typeof uipOpen === 'function'")
            assert pg2.evaluate("document.documentElement.getAttribute('data-theme')") == "light" and pg2.evaluate("UIP.theme") == "light"
            assert pg2.evaluate(BG) == "#f7f7f5", pg2.evaluate(BG)
            pg2.close()
        step("with no stored choice the theme is Light, even on a dark system", default_light_on_dark_system)
        def pick():
            pg.evaluate("document.querySelector('#np-set').click()"); wait_for_js(pg, "!!document.querySelector('#uipset')")
            names = pg.evaluate("[...document.querySelectorAll('input[name=uip-tone]')].map(i => i.closest('label').textContent.trim())")
            assert names == ["Slate", "Paper", "Sage", "Lavender", "Sky"], names
            assert pg.evaluate("document.querySelectorAll('#uipset .chip.tone .tick').length") == 0, "the chosen tint shows by its ring, no tick inside the circle"
            pg.locator("input[name=uip-tone][value=paper]").check()
            wait_for_js(pg, "document.documentElement.getAttribute('data-tone') === 'paper'")
            wait_for_js(pg, f"{BG} === '#f6f0e1'")
        step("Paper colours the page at once", pick)
        def reload_keeps():
            pg.reload(); wait_for_js(pg, "typeof uipOpen === 'function'")
            assert pg.evaluate(BG) == "#f6f0e1", pg.evaluate(BG)
            assert pg.evaluate("JSON.parse(localStorage.getItem('mzlab.prefs')).tone") == "paper"
        step("the choice survives a reload", reload_keeps)
        def first_paint():
            # the inline script of index.html sets data-tone before any other script: seen at DOMContentLoaded
            pg.add_init_script("document.addEventListener('DOMContentLoaded', () => { window.__tone0 = document.documentElement.getAttribute('data-tone'); })")
            pg.reload(); wait_for_js(pg, "typeof uipOpen === 'function'")
            assert pg.evaluate("window.__tone0") == "paper", pg.evaluate("window.__tone0")
        step("the tint is there from the first paint", first_paint)
        def dark_alone():
            pg.evaluate("document.documentElement.setAttribute('data-theme','dark')")
            assert pg.evaluate(BG) == "#14171b", pg.evaluate(BG)
            pg.evaluate("document.documentElement.setAttribute('data-theme','light')")
        step("the dark theme keeps its own colours", dark_alone)
        def undo_and_reset():
            pg.evaluate("document.querySelector('#np-set').click()"); wait_for_js(pg, "!!document.querySelector('#uipset')")
            pg.locator("input[name=uip-tone][value=sage]").check(); wait_for_js(pg, "document.documentElement.getAttribute('data-tone') === 'sage'")
            pg.evaluate("document.querySelector('#np-set').click()"); pg.mouse.click(700, 500); pg.keyboard.press("Control+z"); wait_for_js(pg, "document.documentElement.getAttribute('data-tone') === 'paper'")
            pg.evaluate("uipRestore()"); wait_for_js(pg, "!document.documentElement.hasAttribute('data-tone')")
            assert pg.evaluate(BG) == "#f7f7f5"
        step("undo goes back one tint, Restore defaults to Slate", undo_and_reset)
        def pulita():
            bad = [e for e in r.errs if e[0] in ("pageerror", "console.error")]
            assert not bad, bad
        step("no errors in the console", pulita)
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300])); r.close()
for s in steps: print(" ", s)
sys.exit(1 if [s for s in steps if s[1] != "ok"] else 0)
