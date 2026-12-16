"""Easter eggs (eggs.js): «42» puts a joke line above the real rows of the search box (never an option), the 1 April axis title is on screen
only and never in a saved panel image, the Konami code animates the chromatogram canvas, the About box gets «Don't panic»."""
# covers: mzlab/web/eggs.js, mzlab/web/paletta.js, mzlab/web/help.js, mzlab/web/carica.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
EX = ROOT / "mzlab" / "web" / "esempi"
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL: " + str(e).split("\n")[0][:300]))
r = Run(port=8941, wd="/tmp/wd_eggs")
try:
    with sync_playwright() as p:
        pg = r.page(p); pg.set_viewport_size({"width": 1440, "height": 900})
        pg.set_input_files("#pick", [str(EX / "FullScan-0min.mzML")])
        pg.click("#opbtn"); ready(pg)
        def answer():
            pg.evaluate("document.activeElement && document.activeElement.blur()"); pg.keyboard.press("Control+k"); pg.wait_for_selector("#paletta:not([hidden])")
            pg.fill("#pal-in", "42")
            wait_for_js(pg, "!!document.querySelector('#pal-l li.pal-egg')")
            first = pg.evaluate("(() => { const li = document.querySelector('#pal-l li'); return [li.className, li.getAttribute('role'), li.textContent]; })()")
            assert first[0] == "pal-egg" and first[1] == "presentation" and first[2].startswith("The Answer to the Ultimate Question"), first
            wait_for_js(pg, "document.querySelectorAll('#pal-l li[role=option]').length > 0")      # the real rows are still there, below
            assert pg.evaluate("document.querySelector('#pal-l li[aria-selected=true]').classList.contains('pal-egg')") is False, "Enter must run a real row"
            pg.fill("#pal-in", "421"); wait_for_js(pg, "!document.querySelector('#pal-l li.pal-egg')")
            pg.keyboard.press("Escape")
        step("«42»: the Answer is the first line, not an option; the real rows follow", answer)
        def axis():
            wait_for_js(pg, "!!window.EGGS")
            # the spectrum of the open file, drawn on screen and then for a saved image, with every fillText recorded
            got = pg.evaluate("""async () => {
              const p = E.panels.find(q => q.type === 'spec' && q.cv && q.cv.isConnected); if (!p) return 'no spectrum panel';
              EGGS.today = new Date(2027, 3, 1);
              const seen = [], f0 = CanvasRenderingContext2D.prototype.fillText;
              CanvasRenderingContext2D.prototype.fillText = function (t, ...a) { seen.push(String(t)); return f0.call(this, t, ...a); };
              try {
                await draw(p); const screen = seen.splice(0);
                p._exp = true; EXPORTING = true;
                try { await draw(p); } finally { p._exp = false; EXPORTING = false; }
                const saved = seen.splice(0); await draw(p);
                return [screen.some(t => t.includes('approximately')), saved.some(t => t.includes('approximately')), saved.includes('m/z')];
              } finally { CanvasRenderingContext2D.prototype.fillText = f0; EGGS.today = null; }
            }""")
            assert got == [True, False, True], got
        pg.keyboard.press("ArrowUp")      # the first ↑ loads eggs.js
        step("1 April: «m/z (approximately)» on screen, the saved image keeps «m/z»", axis)
        def konami():
            pg.evaluate("document.activeElement && document.activeElement.blur()")
            for k in ["ArrowUp", "ArrowUp", "ArrowDown", "ArrowDown", "ArrowLeft", "ArrowRight", "ArrowLeft", "ArrowRight", "b", "a"]: pg.keyboard.press(k)
            wait_for_js(pg, "E.panels.some(p => p.type === 'chrom' && p.cv && p.cv.getAnimations().length > 0)")
        step("Konami code: the chromatogram canvas gets its 3 s animation", konami)
        def panic():
            pg.evaluate("document.querySelector('header .hq[data-help=header]').click()")      # the header may have moved it under «⋯»: the click reaches help.js all the same
            wait_for_js(pg, "!!document.querySelector('#helppop [data-egg=panic]')")
            assert pg.is_hidden("#helppop [data-egg=panic]")
            pg.evaluate("document.documentElement.setAttribute('data-logo-gold','')")
            pg.click("#helppop [data-egg=panic]"); wait_for_js(pg, "document.querySelector('#helppop [data-egg=panic]').textContent === '42'")
        step("About: «Don't panic» shows 42", panic)
finally:
    r.close()
for n, s in steps: print(("PASS " if s == "ok" else "FAIL ") + n, "" if s == "ok" else s)
sys.exit(1 if any(s != "ok" for _, s in steps) else 0)
