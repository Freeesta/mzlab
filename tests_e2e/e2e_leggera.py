"""Light mode (leggera.js, docs/agenti/light-mode.md), synthetic files, dev server, signals faked in the page: Auto on a low, discharging battery holds the warm-up of the pointed
folder (no `api/warm` request reaches the engine, the folder says the files are prepared on opening, the switch is in the operation log), plugging in resumes it; the
browser's data saving turns Auto on, plain battery use does not; On and Off override Auto; no signal at all means Auto off with its reason. The preference: keyboard, axe, 390 px.
The service worker's side (no background fill while on, resumed when off) is in tests/sw_cache_node.mjs: the dev server has no service worker."""
# covers: mzlab/web/leggera.js, mzlab/web/riscalda.js, mzlab/web/cartella-puntata.js, mzlab/web/settings.js
import sys, os, base64, tempfile; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pathlib import Path
from lib import *
import synth
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:300]))
AXE = axe_path()
D = Path(tempfile.mkdtemp(prefix="leggera_e2e_")); NAMES = ["a.mzML", "b.mzML"]
for i, n in enumerate(NAMES): synth.write_full(D / n, 5, seed=1 + i)
B64 = {n: base64.b64encode((D / n).read_bytes()).decode() for n in NAMES}
# the signals: a battery the test plugs in and out, data saving it turns on; every warm-up request is counted before it reaches the engine
SIGNALS = """(() => { const b = new EventTarget(); b.charging = %s; b.level = %s; window.__bat = b; window.__warm = 0; window.__save = %s;
  Object.defineProperty(Navigator.prototype, 'getBattery', { value: %s, configurable: true });
  Object.defineProperty(Navigator.prototype, 'connection', { get: () => (%s ? { saveData: window.__save, addEventListener() {} } : undefined), configurable: true });
  window.showDirectoryPicker = async () => (await navigator.storage.getDirectory()).getDirectoryHandle('prova', { create: true }); })()"""
PUT = """async ([path, b64]) => { const d = await (await navigator.storage.getDirectory()).getDirectoryHandle('prova', { create: true });
  const w = await (await d.getFileHandle(path, { create: true })).createWritable(); await w.write(Uint8Array.from(atob(b64), c => c.charCodeAt(0))); await w.close(); }"""
NOSTART = "try{localStorage.setItem('mzlab.tour.lr',JSON.stringify({state:'skipped'}));localStorage.setItem('mzlab.bar.hint','1');localStorage.setItem('mzlab.panels.side_by_side.hint','1');}catch(_){}"
AXE_RUN = """(sel) => axe.run(document.querySelector(sel), {runOnly: {type: 'tag', values: ['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa']}})
  .then(r => r.violations.filter(v => ['serious','critical'].includes(v.impact)).map(v => v.id))"""
r = Run(port=8830 + 171, wd="/tmp/wd_leggera")
def launch(p, **kw):
    kw = dict(viewport={"width": 1500, "height": 1400}, reduced_motion="reduce", **kw)
    try: return p.chromium.launch_persistent_context(tempfile.mkdtemp(prefix="leggera_prof_"), **kw)
    except Exception:          # a Playwright without its own headless shell (the cloud image): the Chromium that is installed
        exe = next(Path("/opt/pw-browsers").glob("chromium-*/chrome-linux64/chrome"), None); assert exe, "no Chromium"
        return p.chromium.launch_persistent_context(tempfile.mkdtemp(prefix="leggera_prof_"), executable_path=str(exe), **kw)
def page(ctx, charging="false", save="false", level="0.9", battery=True, connection=True, mode=None):
    pg = ctx.new_page(); pg.on("pageerror", lambda e: r.errs.append(("pageerror", str(e))))
    pg.add_init_script("try{sessionStorage.setItem('mzlab.coiReload',new URLSearchParams(location.search).get('ripn')||'1');}catch(_){}")      # no isolating reload mid-test (lib.Run.page does the same)
    pg.add_init_script(NOSTART + ("localStorage.setItem('mzlab.light','%s');" % mode if mode else "localStorage.removeItem('mzlab.light');"))
    pg.add_init_script(SIGNALS % (charging, level, save, "async () => window.__bat" if battery else "undefined", "true" if connection else "false"))
    pg.goto(f"http://127.0.0.1:{r.port}/"); pg.wait_for_selector("#cartpick", timeout=60000)
    pg.wait_for_function("window.LEGGERA", timeout=60000); pg.evaluate("window.LEGGERA.known")
    # counted outermost, once the page has put its own engine route on fetch: every warm-up request is seen before it reaches the engine
    pg.evaluate("(() => { const f = window.fetch; window.fetch = (u, o) => { if (String(u).includes('api/warm')) window.__warm++; return f(u, o); }; })()")
    return pg
def state(pg): return pg.evaluate("window.LEGGERA.state()")
try:
    with sync_playwright() as p:
        ctx = launch(p)
        pg = page(ctx, level="0.1")
        for n in NAMES: pg.evaluate(PUT, [n, B64[n]])
        def held_on_battery():
            assert state(pg) == {"on": True, "mode": "auto", "signal": "low-battery"}, state(pg)
            pg.click("#cartpick"); pg.wait_for_selector("#cartbody .cprow")
            pg.wait_for_function("window.RISCALDA && window.RISCALDA.held()", timeout=60000); hold(pg, 3000)
            assert pg.evaluate("window.__warm") == 0, "a warm-up request reached the engine on battery"
            assert pg.evaluate("Object.keys(window.RISCALDA.state().finished).length") == 0
            assert "prepared when you open them" in pg.inner_text("#cartinfo")
            ops = pg.evaluate("(typeof NB !== 'undefined' && NB.ops || []).filter(o => o.op === 'light_mode').map(o => [o.actor, o.state, o.signal, !!o.t])")
            assert ops == [["auto", "on", "low-battery", True]], ops
        step("Auto on a low battery: no warm-up request, the folder says why, the switch is logged", held_on_battery)
        def resumes_on_mains():
            pg.evaluate("window.__bat.charging = true; window.__bat.dispatchEvent(new Event('chargingchange'))")
            pg.wait_for_function("Object.keys(window.RISCALDA.state().finished).length >= 2", timeout=120000)
            n, f = pg.evaluate("window.__warm"), pg.evaluate("window.RISCALDA.state().finished")
            assert n == 2 and state(pg)["signal"] == "mains", (n, f, state(pg))
            ops = pg.evaluate("NB.ops.filter(o => o.op === 'light_mode').map(o => [o.actor, o.state, o.signal])")
            assert ops[-1] == ["auto", "off", "mains"], ops
        step("plugged in: the warm-up resumes and the switch is logged", resumes_on_mains)
        pg.close()
        def overrides():
            a = page(ctx, charging="false", mode="off"); s1 = state(a); a.close()
            b = page(ctx, charging="true", mode="on"); s2 = state(b); b.close()
            c = page(ctx, charging="true", save="true"); s3 = state(c); c.close()
            e = page(ctx, charging="false", level="0.9"); s5 = state(e); e.close()
            d = page(ctx, battery=False, connection=False); s4 = state(d)
            assert s5 == {"on": False, "mode": "auto", "signal": "battery"}, s5
            assert s1 == {"on": False, "mode": "off", "signal": "off"}, s1
            assert s2 == {"on": True, "mode": "on", "signal": "on"}, s2
            assert s3 == {"on": True, "mode": "auto", "signal": "save-data"}, s3
            assert s4 == {"on": False, "mode": "auto", "signal": "none"}, s4
            d.click("#np-set"); d.wait_for_selector("#uip-light-st")
            assert "no battery or data-saving signal" in d.inner_text("#uip-light-st")
            d.close()
        step("Off and On override Auto; a discharging battery with a good level leaves Auto off; data saving turns it on; no signal means off, with the reason", overrides)
        def preference():
            q = page(ctx, charging="true")
            q.set_viewport_size({"width": 390, "height": 844})
            q.click("#np-set"); q.wait_for_selector("input[name=uip-light][value=auto]", state="attached")
            assert q.evaluate("document.querySelector('[role=radiogroup][aria-labelledby=uip-light-l]') !== null")
            q.focus("input[name=uip-light][value=auto]"); q.keyboard.press("ArrowRight")
            assert q.evaluate("document.querySelector('input[name=uip-light]:checked').value") == "on"
            assert state(q)["on"] and q.evaluate("localStorage.getItem('mzlab.light')") == "on"
            assert "is on" in q.inner_text("#uip-light-st")
            box = q.evaluate("(() => { const r = document.getElementById('uipset').getBoundingClientRect(); return [r.left, r.right]; })()")
            assert box[0] >= 0 and box[1] <= 390, box
            if AXE: q.add_script_tag(path=AXE); bad = q.evaluate(AXE_RUN, "#uipset"); assert bad == [], bad
            else: raise AssertionError("axe-core not available")
            q.keyboard.press("ArrowRight")
            assert q.evaluate("localStorage.getItem('mzlab.light')") == "off" and not state(q)["on"]
            q.close()
        step("the preference: arrows choose, 390 px, axe", preference)
        ctx.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300]))
for s in steps: print("  ", s)
bad = [s for s in steps if s[1] != "ok"]
r.close() if hasattr(r, "srv") else None
sys.exit(1 if bad or any(e for e in r.errs if e[0] in ("pageerror",)) else 0)
