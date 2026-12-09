"""Lab variant of the site (MZLAB_LAB=1): only Data and Draw, expiry page, no banner, noindex; the normal build is left alone.
Builds both sites and serves them. Run from the repo root: python3 tests_e2e/e2e_lab.py  """
import functools, http.server, os, socket, subprocess, sys, tempfile, threading
from pathlib import Path
from playwright.sync_api import sync_playwright
HERE = Path(__file__).resolve().parent; ROOT = HERE.parent
sys.path.insert(0, str(HERE)); import lib  # noqa: F401,E402  (patches wait_for_function for the CSP)
from lib import free_port, mz, wait_for_js; from lib_sito import add_wasm  # noqa: E402
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL line %d: %s" % (e.__traceback__.tb_next.tb_lineno if e.__traceback__.tb_next else 0, str(e)[:500])))
tmp = Path(tempfile.mkdtemp()); procs = []
def build(name, lab):
    env = {k: v for k, v in os.environ.items() if not k.startswith("MZLAB_LAB")}
    if lab: env.update(MZLAB_LAB="1", MZLAB_LAB_EXPIRES="2026-12-29")
    subprocess.run([sys.executable, str(ROOT / "tools" / "build_site.py"), "--out", str(tmp / name)], check=True, env=env)
    add_wasm(tmp / name)
    port = free_port()
    procs.append(subprocess.Popen([sys.executable, str(HERE / "servi.py"), str(port), str(tmp / name)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
    return f"http://127.0.0.1:{port}/"
LAB = build("lab", True); NORMAL = build("normal", False)
for u in (LAB, NORMAL):          # wait for the servers to listen (state, not a pause)
    port = int(u.rsplit(":", 1)[1].strip("/"))
    while True:
        try: socket.create_connection(("127.0.0.1", port), timeout=1).close(); break
        except OSError: pass
def slow_lab():
    """The lab site from a server that sends the first 2 KB of the page, waits for the request of lab.js, sends the rest and only then answers lab.js:
    the browser reads ahead what it has of the page while the guard is still on its way (no pause: each side waits for the other's step)."""
    html = (tmp / "lab" / "index.html").read_bytes(); asked, sent = threading.Event(), threading.Event()
    class H(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
        def do_GET(self):
            if self.path.split("?")[0] != "/":
                if "lab.js" in self.path: asked.set(); sent.wait(30)
                return super().do_GET()
            self.send_response(200); self.send_header("Content-Type", "text/html; charset=utf-8"); self.send_header("Content-Length", str(len(html))); self.end_headers()
            self.wfile.write(html[:2048]); self.wfile.flush(); asked.wait(30); self.wfile.write(html[2048:]); self.wfile.flush(); sent.set()
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(H, directory=str(tmp / "lab"))); srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{srv.server_address[1]}/"
ADMIN = "try{localStorage.setItem('mzlab.admin','1');localStorage.setItem('mzlab.tour.lr',JSON.stringify({state:'skipped'}));}catch(_){}"      # the administrator mode stays off in the lab; Tabui and mzFlow no longer depend on it
CLOCK = "(()=>{const R=Date,t=R.parse('%s');class D extends R{constructor(...a){a.length?super(...a):super(t)}static now(){return t}};window.Date=D})()"      # fake clock
NAV = "[...document.querySelectorAll('#nav button')].map(b => b.dataset.v)"
try:
    with sync_playwright() as p:
        b = p.chromium.launch()
        def page(url, init, hash=""):
            ctx = b.new_context(viewport={"width": 1500, "height": 1000}); pg = ctx.new_page(); pg.add_init_script(init)
            reqs = []; pg.on("request", lambda r: reqs.append(r.url)); pg.goto(url + hash, wait_until="commit"); return pg, reqs
        def ready(pg, sel="#drop"):      # the first visit reloads once for cross-origin isolation (browser.js isolateOnce): assert only on the page that stays
            pg.wait_for_selector(sel, timeout=120000); pg.wait_for_function("crossOriginIsolated === true", timeout=60000); pg.wait_for_selector(sel, timeout=120000)
        def hidden():
            pg, reqs = page(LAB, ADMIN + CLOCK % "2026-10-29T12:00:00Z")      # admin flag already set: the lab must not honour it
            ready(pg)
            assert pg.evaluate("window.QTOOLS ? QTOOLS.list().length : 0") == 0 and pg.evaluate(NAV) == ["data", "draw"], pg.evaluate(NAV)
            assert not [u for u in reqs if "mzfinder/" in u]      # the small loader script is part of the page, inert in the lab (window.MZLAB_LAB); the mzFlow package is never fetched, reqs
            assert not pg.evaluate("document.querySelector('#v-flow, [data-v=flow]')")
            assert pg.evaluate("localStorage.getItem('mzlab.admin')") is None
            for _ in range(5): pg.click(".logo")                      # the five clicks of the administrator mode
            pg.wait_for_function("document.querySelector('.logo').style.opacity !== '0'", timeout=15000)
            assert pg.evaluate("window.QTOOLS ? QTOOLS.list().length : 0") == 0 and pg.evaluate(NAV) == ["data", "draw"]
            assert pg.evaluate("document.querySelector('meta[name=robots]').content") == "noindex,nofollow"
            assert pg.evaluate("window.MZLAB_LAB.expires") == "2026-12-29"
        step("lab: mzFlow is hidden, even with the administrator flag and the five clicks", hidden)
        def routes():
            for h in ("#/flow", "#/attributio", "#/theory", "#/practice"):
                pg, _ = page(LAB, CLOCK % "2026-10-29T12:00:00Z", h)
                ready(pg)
                assert pg.evaluate("location.hash") == "#/data" and pg.evaluate("location.pathname.endsWith('/')"), (h, pg.url)
            pg, _ = page(LAB, CLOCK % "2026-10-29T12:00:00Z", "#/draw"); ready(pg, "#v-draw:not([hidden])")
            assert pg.evaluate("location.hash") == "#/draw"
        step("lab: other addresses go back to #/data, #/draw stays", routes)
        def nolists():      # the reference-lists panel (barra.js, feature "lists") exists in the main site only; a saved layout that points at it must not break the page
            pg, _ = page(LAB, CLOCK % "2026-10-29T12:00:00Z" + "try{for(const k of ['mzlab.bar.lr','mzlab.bar.hr'])localStorage.setItem(k,JSON.stringify({tab:'lists',open:true}))}catch(_){}"); ready(pg)
            pg.wait_for_function("window.BARRA && window.FEATURES", timeout=120000)
            assert pg.evaluate("FEATURES.lists") is False and pg.evaluate("document.querySelector('#np-liste, #sb-panel-lists')") is None
            assert pg.evaluate("BARRA.setTab('lists'), document.querySelector('#sb-panel-lists')") is None
            assert pg.evaluate("document.querySelector('#sb-panel-file') !== null")
            pg2, _ = page(NORMAL, CLOCK % "2026-10-29T12:00:00Z"); ready(pg2)
            pg2.wait_for_function("window.BARRA && window.FEATURES", timeout=120000)
            assert pg2.evaluate("FEATURES.lists") is True and pg2.evaluate("document.querySelector('#np-liste') !== null && document.querySelector('#sb-panel-lists') !== null")
            for lang in ("en", "it"):      # the tour step on the toolbar names no lists in the lab
                pg3, _ = page(LAB + "?lang=" + lang, CLOCK % "2026-10-29T12:00:00Z"); ready(pg3)
                pg3.wait_for_function("window.I18N && I18N.t('tour.bar.text.lab') !== 'tour.bar.text.lab'", timeout=60000)
                assert not pg3.evaluate("/liste|reference lists/i.test(I18N.t('tour.bar.text.lab'))")
        step("lab: no reference-lists panel nor button, saved tab harmless; main site keeps both", nolists)
        def banner():
            pg, _ = page(LAB, CLOCK % "2026-10-29T12:00:00Z"); ready(pg)
            assert pg.evaluate("document.querySelector('#lab-banner')") is None and pg.evaluate("document.body.innerText.includes('29 Dec')") is False
        step("lab: no banner and no date shown", banner)
        def expiry():
            pg, reqs = page(LAB, CLOCK % "2026-12-30T00:00:00Z")
            pg.wait_for_selector("main[role=alert]", timeout=30000)
            t = pg.inner_text("main"); assert "expired" in t, t
            assert pg.evaluate("document.querySelector('#drop')") is None and pg.evaluate("typeof E") == "undefined"
            assert not [u for u in reqs if "carica.js" in u or "/wasm/" in u], reqs
            pg, _ = page(LAB, CLOCK % "2026-12-29T23:59:59Z"); pg.wait_for_selector("#drop", timeout=120000)      # the last day is still valid
        step("lab: expiry page after the date, no app loaded", expiry)
        def expiry_slow():
            pg, reqs = page(slow_lab(), CLOCK % "2026-12-30T00:00:00Z")
            pg.wait_for_selector("main[role=alert]", timeout=30000)
            assert pg.evaluate("document.querySelector('#drop')") is None and pg.evaluate("typeof E") == "undefined"
            assert [u.rsplit("/", 1)[1] for u in reqs] == ["", "lab.js"], reqs      # the browser read the page ahead while lab.js was on its way and asked for nothing
        step("lab: expiry page with the page in two pieces around a waiting lab.js, nothing asked but lab.js", expiry_slow)
        def noexamples():
            assert not (tmp / "lab" / "static" / "esempi").exists() and not list((tmp / "lab").rglob("*.mzML"))
            assert sorted(f.name for f in (tmp / "lab").rglob("esempio-*.png")) == ["esempio-frammentazione.png", "esempio-trasformazione.png"]      # only Draw's two example drawings
            pg, reqs = page(LAB, CLOCK % "2026-10-29T12:00:00Z"); ready(pg)
            assert pg.evaluate("(() => { const e = document.querySelector('#demo'); return !e || e.offsetParent === null })()"), "example chooser visible"
            assert not pg.is_visible("#demobtn") and not pg.is_visible("#demochoice")
            pg.wait_for_function("typeof setView === 'function'", timeout=120000); pg.evaluate("setView('draw')"); pg.wait_for_selector("#v-draw:not([hidden])", timeout=120000)      # setView comes from a script loaded after #drop exists
            assert pg.evaluate("document.body.innerText.includes('example files')") is False
            assert pg.evaluate("TOUR.caricaEsempio.toString().includes('esempi')") is False
            assert not [u for u in reqs if "/esempi/" in u or "esempio-" in u], reqs
            assert pg.evaluate("fetch('static/esempi/FullScan-15min.mzML').then(r => r.status)") == 404
            # Draw's «See an example drawing» works: the dialog shows both drawings, loaded from the lab build
            assert pg.is_visible("#ex-link"), "example drawing link hidden"
            assert pg.inner_text("#ex-link").strip() == pg.evaluate("I18N.t('draw.example.link')")
            wait_for_js(pg, "!!window.TPDraw", timeout=120000)      # the link is in the page before draw.js (a lazy module) binds its click
            pg.click("#ex-link"); pg.wait_for_selector("#bigdlg[open] #bigbody img", timeout=10000)
            pg.wait_for_function("[...document.querySelectorAll('#bigbody img')].every(i => i.complete && i.naturalWidth > 0)", timeout=15000)
            srcs = pg.evaluate("[...document.querySelectorAll('#bigbody img')].map(i => i.getAttribute('src'))")
            assert srcs == ["static/esempio-trasformazione.png", "static/esempio-frammentazione.png"], srcs
            assert all(pg.evaluate("[...document.querySelectorAll('#bigbody img')].map(i => !!i.alt)"))
            pg.keyboard.press("Escape"); pg.wait_for_function("!document.querySelector('#bigdlg').open", timeout=5000)
            assert not [u for u in reqs if "/esempi/" in u and not u.endswith("/esempi/FullScan-15min.mzML")], reqs      # only the 404 probe above
        step("lab: no example files shipped and no example entry points; Draw's example drawings open", noexamples)
        def tour():
            pg, _ = page(LAB, ADMIN + CLOCK % "2026-10-29T12:00:00Z"); errs = []
            pg.on("pageerror", lambda e: errs.append(str(e))); pg.on("console", lambda m: m.type == "error" and errs.append(m.text))
            ready(pg); wait_for_js(pg, "typeof TOUR !== 'undefined' && typeof setView === 'function'", 120000)
            pg.click("#np-set"); pg.wait_for_selector("#uip-tour", timeout=30000)
            assert pg.inner_text("#uip-tour").strip() == "Take tour", pg.inner_text("#uip-tour")
            pg.click("#uip-tour"); pg.wait_for_selector("#tour-dialog", timeout=30000)
            assert "Load a file to continue" in pg.inner_text("#tour-dialog"), pg.inner_text("#tour-dialog")
            assert "example file" not in pg.inner_text("body")
            pg.set_input_files("#pick", [mz("B_FullMass-t0")]); pg.click("text=Load data")      # the card waits, then the tour goes on with the data
            wait_for_js(pg, "!document.getElementById('tour-dialog').innerText.includes('Load a file to continue')", 60000)
            assert pg.is_visible("#tour-dialog")
            pg.keyboard.press("Escape"); wait_for_js(pg, "!document.getElementById('tour-dialog')")
            pg.click("#np-set"); pg.wait_for_selector("#uip-tour", timeout=30000)      # one file loaded: same label, the tour starts on the data at once
            assert pg.inner_text("#uip-tour").strip() == "Take tour"
            pg.click("#uip-tour"); pg.wait_for_selector("#tour-dialog", timeout=30000)
            assert "Load a file to continue" not in pg.inner_text("#tour-dialog")
            assert not errs, errs
        step("lab: the tour runs with no file (waits at the first data step) and with one file, no console errors", tour)
        def gap():
            GAP = "() => { const b = [...document.querySelectorAll('#nav button')].filter(x => x.offsetParent)[0].getBoundingClientRect(), t = document.getElementById('sb-toggle').getBoundingClientRect(); return b.left - t.right }"
            pg, _ = page(LAB, CLOCK % "2026-10-29T12:00:00Z"); ready(pg, "#sb-toggle"); pg.wait_for_function("typeof setView === 'function'", timeout=120000)
            g = pg.evaluate(GAP); assert 0 <= g < 140, g
            pg.set_viewport_size({"width": 390, "height": 800}); pg.evaluate("n => new Promise(ok => { const f = () => (--n > 0 ? requestAnimationFrame(f) : ok()); requestAnimationFrame(f) })", 3)
            h = pg.evaluate("(() => { const h = document.querySelector('header'); return [h.scrollWidth, h.clientWidth] })()"); assert h[0] <= h[1] + 2, ("header clipped at phone width", h)
        step("lab: the panels button sits left of the first tab (gap < 140 px, the logo and name between), phone width fits", gap)
        def normal():
            pg, reqs = page(NORMAL, ""); ready(pg)
            assert pg.evaluate("document.querySelector('#lab-banner')") is None and pg.evaluate("typeof MZLAB_LAB") == "undefined"
            assert not [u for u in reqs if u.split("?")[0].endswith("/lab.js")], reqs
            pg.wait_for_selector('#nav button[data-v="flow"]', timeout=60000)      # no flag, no click: mzFlow is in the header of the normal build
            assert pg.evaluate(NAV)[:2] == ["data", "draw"] and pg.evaluate("localStorage.getItem('mzlab.admin')") is None
        step("normal build: no lab, mzFlow visible at first load", normal)
        b.close()
finally:
    for pr in procs: pr.terminate()
fails = [s for s in steps if s[1] != "ok"]
for s in steps: print("  ", s)
sys.exit(1 if fails else 0)
