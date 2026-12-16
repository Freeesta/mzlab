"""Chromatogram cascade of the RT x m/z map (mappa-cascade.js, `api/mapcascade`): opened from the «Cascade» button of the 2D map panel on a low resolution
file: it lists the strong m/z lowest first, the number of channels follows the field, the canvas draws, Esc closes and the focus goes back to the button."""
# covers: mzlab/web/mappa-cascade.js, mzlab/web/mappa.js, mzlab/web/lr-map.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
EX = ROOT / "mzlab" / "web" / "esempi"
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:240]))
r = Run(port=8840, wd="/tmp/wd_mappa_cascade")
BTN = ".pnl.map [data-o=cascade]"
INK = "(()=>{const c=document.querySelector('dialog.casc canvas');const g=c.getContext('2d');const d=g.getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=4)if(d[i])n++;return n})()"
try:
    with sync_playwright() as p:
        b = p.chromium.launch(); r.b = b
        pg = b.new_context(viewport={"width": 1440, "height": 950}).new_page()
        pg.on("pageerror", lambda e: r.errs.append(("pageerror", str(e))))
        pg.goto(f"http://127.0.0.1:{r.port}/"); ready(pg)
        pg.set_input_files("#pick", [str(EX / "FullScan-0min.mzML")]); wait_for_js(pg, "document.querySelectorAll('#flist input[data-k=use]').length>=1")
        pg.click("#opbtn"); ready(pg); pg.click("#np-map"); ready(pg)
        pg.locator(BTN).scroll_into_view_if_needed()
        def opens():
            pg.locator(BTN).click(); pg.wait_for_selector("dialog.casc[open]")
            wait_for_js(pg, "window.__casc && window.__casc.last && window.__casc.last.channels.length > 0")
            ch = pg.evaluate("window.__casc.last.channels.map(c => c.mz)")
            assert len(ch) <= 15 and ch == sorted(ch), ch
            assert pg.evaluate("atob(__casc.last.sampled).length === __casc.last.nrt")
            wait_for_js(pg, INK + " > 200"); pg.screenshot(path=SH + "cascade_lr.png")
        step("«Cascade» opens, the channels come lowest m/z first and the canvas draws", opens)
        def apex():
            y = pg.evaluate("""() => {
                const cv = document.createElement('canvas'), g = cv.getContext('2d'), ys = [];
                g.lineTo = (x,y) => ys.push(y);
                const data = btoa(String.fromCharCode(...new Uint8Array(new Float32Array([0,1,0]).buffer)));
                __casc.paint(cv, {nrt:3,rt0:0,rt1:1,channels:[{mz:100,height:1,data}]}, 800, 600);
                return Math.min(...ys);
            }""")
            assert 0 < y < 300, y
        step("the apex of a single channel fits inside the canvas", apex)
        def sampled():
            points = pg.evaluate("""() => {
                const cv = document.createElement('canvas'), g = cv.getContext('2d'), path = [];
                g.moveTo = g.lineTo = (x,y) => { if (g.lineWidth > 1) path.push([x,y]); };
                const data = btoa(String.fromCharCode(...new Uint8Array(new Float32Array([0,2,0,0,2]).buffer)));
                const sampled = btoa(String.fromCharCode(0,1,0,1,1));
                __casc.paint(cv, {nrt:5,rt0:0,rt1:5,sampled,channels:[{mz:100,height:2,data}]}, 656, 200);
                return path;
            }""")
            assert points == [[228,10], [428,170], [528,10]], points
        step("empty RT bins are skipped and a measured zero stays on its own bin centre", sampled)
        def count():
            pg.fill("dialog.casc [data-c=n]", "4"); pg.keyboard.press("Tab")
            wait_for_js(pg, "window.__casc.last?.n === 4"); assert pg.evaluate("window.__casc.last.channels.length") <= 4
            pg.uncheck("dialog.casc [data-c=bg]"); wait_for_js(pg, "window.__casc.last?.bg === false")
        step("the number of channels and the background switch follow the controls", count)
        def failed_reload():
            pg.evaluate("""() => {
                const original = window.fetch;
                window.fetch = (url, ...args) => String(url).startsWith('api/mapcascade?')
                    ? Promise.reject(new Error('synthetic failure')) : original(url, ...args);
                try { document.querySelector('dialog.casc [data-c=bg]').click(); }
                finally { window.fetch = original; }
            }""")
            wait_for_js(pg, "document.querySelector('.casc-msg').textContent === 'synthetic failure'")
            assert pg.evaluate("!window.__casc.last")
            assert pg.locator("dialog.casc [data-c=png]").is_disabled()
            assert pg.locator("dialog.casc [data-c=svg]").is_disabled()
            assert pg.locator("dialog.casc .tdbtn").is_disabled()
            assert pg.evaluate(INK) == 0
            pg.uncheck("dialog.casc [data-c=bg]")
            wait_for_js(pg, "!!window.__casc.last")
            assert pg.locator("dialog.casc [data-c=png]").is_enabled()
        step("failed reload clears the previous result and disables both exports until retry", failed_reload)
        def figure():
            with pg.expect_download() as dl:
                pg.click("dialog.casc [data-c=svg]")
            path = dl.value.path(); text = open(path, encoding="utf-8").read()
            n = pg.evaluate("window.__casc.last.channels.length")
            assert dl.value.suggested_filename.endswith("_cascade.svg"), dl.value.suggested_filename
            assert text.startswith("<svg") and text.rstrip().endswith("</svg>"), text[:80]
            # one polyline per channel, plus the baselines and the axis the figure draws itself
            assert text.count("<polyline") >= n, (text.count("<polyline"), n)
            for mz in pg.evaluate("window.__casc.last.channels.map(c => c.mz)"):
                assert f"{mz:.1f}" in text, mz
        step("«SVG» saves the figure drawn by the lazy Rust module with every channel", figure)
        def closes():
            pg.keyboard.press("Escape"); wait_for_js(pg, "!document.querySelector('dialog.casc')")
            assert pg.evaluate("document.activeElement && document.activeElement.dataset.o") == "cascade"
        step("Esc closes and the focus goes back to the button", closes)
        assert not r.errs, r.errs
        b.close()
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300]))
for s in steps: print(" ", s)
r.report()
