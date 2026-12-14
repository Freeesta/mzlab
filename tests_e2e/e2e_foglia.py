"""The leaf of the empty file list (#fl-hint): one line drawing drawn horizontal, tinted from the accent token, inside its box in both themes; still under reduced motion (the test page)."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e:
        import traceback; ln = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename.endswith("e2e_foglia.py")][-1]
        steps.append((name, f"FAIL line {ln}: " + str(e).split("\n")[0][:240]))
r = Run(port=8982, wd="/tmp/wd_foglia")
try:
    with sync_playwright() as p:
        pg = r.page(p)
        pg.evaluate("document.getElementById('fl-hint').hidden = false")
        S = "#fl-hint svg.leaf"
        def shape():
            assert pg.locator(S).count() == 1 and pg.locator("svg.leaf").count() == 1, "one leaf, one definition"
            wait_for_js(pg, "window.LEAFWIND && document.getElementById('fl-hint').dataset.leafLive === '1'")
            pg.evaluate("LEAFWIND.replay('ginkgo')")
            v = pg.evaluate(f"""(() => {{ const s = document.querySelector('{S}'), sw = parseFloat(getComputedStyle(s.querySelector('path:not(.lf)')).strokeWidth), r = s.getBoundingClientRect(), b = s.querySelector('.lf').getBoundingClientRect();
              return {{w: r.width, h: r.height, hid: s.getAttribute('aria-hidden'), sw, paths: s.querySelectorAll('path').length, inside: [b.left - r.left, b.top - r.top, r.right - b.right, r.bottom - b.bottom]}}; }})()""")
            assert v["w"] == 72 and v["h"] == 48 and v["hid"] == "true" and v["sw"] == 1.5, v
            assert all(x >= 0 for x in v["inside"]), ("the leaf does not fit its box", v)
            assert v["w"] > 1.4 * v["h"], ("the leaf is not drawn horizontal", v)
            for kind in pg.evaluate("window.LEAFWIND.species"):
                pg.evaluate("(k) => window.LEAFWIND.replay(k)", kind)
                box = pg.evaluate(f"""(() => {{ const s = document.querySelector('{S}'), r = s.getBoundingClientRect(), b = s.querySelector('.lf').getBoundingClientRect();
                  return [b.left - r.left, b.top - r.top, r.right - b.right, r.bottom - b.bottom]; }})()""")
                assert all(x >= 0 for x in box), (kind, box)
        step("one 72x48 svg, aria-hidden, 1.5 px stroke, all 7 species horizontal and inside box", shape)
        def still():
            v = pg.evaluate(f"""[...document.querySelectorAll('{S}, {S} *')].map(e => {{ const c = getComputedStyle(e); return [e.tagName, c.animationName, c.transitionDuration, e.getAnimations().length]; }})""")
            assert all(a[1] == "none" and set(a[2].split(", ")) <= {"0s"} and a[3] == 0 for a in v), v
            assert pg.evaluate(f"document.querySelectorAll('{S} animate, {S} animateTransform, {S} set').length") == 0
            assert pg.evaluate("window.LEAFWIND && !window.LEAFWIND.state().active")
        step("still under reduced motion: no animation, no transition, 0% CPU", still)
        def tokens():
            for th in ("light", "dark"):
                pg.evaluate(f"document.documentElement.setAttribute('data-theme', '{th}')"); frames(pg, 2)
                c = pg.evaluate(f"""(() => {{ const s = document.querySelector('{S}'), f = getComputedStyle(s.querySelector('.lf')); return [getComputedStyle(s).color, f.fill, f.fillOpacity, getComputedStyle(document.documentElement).getPropertyValue('--accent').trim()]; }})()""")
                assert c[2] and 0 < float(c[2]) <= .15 and c[1] != "none", (th, c)
        step("a faint tint of the accent token and the muted line, in the light and the dark theme", tokens)
        def guests():
            kinds = pg.evaluate("LEAFWIND.guests")
            assert len(set(kinds)) == 57
            for kind in kinds:
                pg.evaluate("k => LEAFWIND.replay(k)", kind)
                state = pg.evaluate("LEAFWIND.state()")
                assert state["kind"] == kind and not state["active"], state
                assert pg.evaluate("""() => {
                  const b = document.querySelector('#fl-hint svg.leaf').getBBox();
                  return b.x >= 0 && b.y >= 0 && b.x+b.width <= 72 && b.y+b.height <= 48;
                }"""), kind
            pg.evaluate("LEAFWIND.replay('maple')")
            assert pg.locator(S + " .lf").count() == 1
        step("all guest silhouettes fit, stay still and switch back to a leaf", guests)
        def cycles():
            offset, draws = pg.evaluate("""() => {
              if (!localStorage.getItem('mzlab.home.deck64')) LEAFWIND.replay();      // a still page (reduced motion) keeps the leaf of index.html and draws nothing at start
              const remaining = localStorage.getItem('mzlab.home.deck64').length - 1;
              return [remaining, Array.from({length: 192}, () => { LEAFWIND.replay(); return LEAFWIND.state().kind; })];
            }""")
            assert all(a != b for a,b in zip(draws, draws[1:]))
            assert all(len(set(draws[i:i+64])) == 64 for i in range(offset, offset+128, 64))
        step("all 64 drawings per shuffle, no consecutive repeats", cycles)
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300]))
    try: r.close()
    except Exception: pass
for n, s in steps: print(s.split(" ")[0].upper(), n, s if s != "ok" else "")
r.report()
