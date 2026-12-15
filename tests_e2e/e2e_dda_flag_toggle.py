"""DDA-FLAGS-TOGGLE: the switch that shows or hides the MS2 flags is in the header of the Full Scan spectrum (always in view, not only in the shared bar),
works as a toggle, and goes into the «⋯» menu when the panel is narrow."""
# covers: mzlab/web/azioni-barra.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from lib_hr import synth, load
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e:
        import traceback; ln = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename.endswith("e2e_dda_flag_toggle.py")][-1]
        steps.append((name, f"FAIL line {ln}: " + str(e).split("\n")[0][:240]))
D = synth("ddatoggle")
r = Run(port=8985, wd="/tmp/wdddatoggle")
S1 = "E.panels.find(p=>p.type==='spec'&&p.duo!=null)"
BTN = f"{S1}.el.querySelector('.hd [data-a=ms2mk]')"
try:
    with sync_playwright() as p:
        pg = r.page(p)
        load(pg, [D / "HR_DDA-Exploris-t30.mzML"], 6000, 2)
        wait_for_js(pg, f"(()=>{{const s={S1};return s&&s._a&&DDA.ready(s.k)&&s._a.markN!=null}})()", 60000); ready(pg)
        def in_header():
            wait_for_js(pg, f"(()=>{{const b={BTN};return !!b&&!b.hidden&&b.getAttribute('aria-pressed')==='true'}})()")
            v = pg.evaluate(f"(()=>{{const b={BTN},s={S1};const r=b.getBoundingClientRect(),h=s.el.querySelector('.hd').getBoundingClientRect();return {{w:r.width,h:r.height,inside:r.right<=h.right+1&&r.left>=h.left,bar:!!document.querySelector('#pbar [data-a=ms2mk]')}}}})()")
            assert v["w"] >= 24 and v["h"] >= 24 and v["inside"] and not v["bar"], v
        step("the flags switch is in the spectrum header, on by default, 24 px, not repeated in the shared bar", in_header)
        def toggles():
            pg.evaluate(f"{S1}.el.scrollIntoView({{block:'center'}})"); pg.evaluate(f"{BTN}.click()")
            wait_for_js(pg, f"(()=>{{const s={S1};return markOn(s)===false&&{BTN}.getAttribute('aria-pressed')==='false'}})()")
            pg.evaluate(f"{BTN}.click()")
            wait_for_js(pg, f"(()=>{{const s={S1};return markOn(s)===true&&{BTN}.getAttribute('aria-pressed')==='true'}})()")
        step("a click hides the flags and a second click shows them again", toggles)
        def narrow():
            pg.set_viewport_size({"width": 600, "height": 1400})
            wait_for_js(pg, f"(()=>{{const b={BTN};return !!b&&(!!b.closest('.hmore')||b.getBoundingClientRect().right<={S1}.el.getBoundingClientRect().right+1)}})()")
            v = pg.evaluate(f"(()=>{{const b={BTN},s={S1};return {{more:!!b.closest('.hmore'),over:s.el.querySelector('.hd').scrollWidth>s.el.querySelector('.hd').clientWidth+1}}}})()")
            assert not v["over"], v
        step("at 600 px the header does not overflow: the switch stays or goes into «⋯»", narrow)
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300]))
    try: r.close()
    except Exception: pass
for n, s in steps: print(s.split(" ")[0].upper(), n, s if s != "ok" else "")
r.report()
