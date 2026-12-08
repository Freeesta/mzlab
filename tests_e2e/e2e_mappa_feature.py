"""Rows of the feature table as markers on the RT x m/z map (mappa-feat.js, switch «features» of the map bar; the table publishes `window.mzfeat`).
The table is mounted with a stub session whose rows sit on the brightest cell of the example map: off by default and remembered, one marker per row present in the
shown file (the file of the other column has none), a click on a marker opens the row in the table and «How it is extracted» on its window, a row opened in the
table centres the zoomed map on it, the arrows keep the markers, thousands of rows are capped and counted. LR example files."""
# covers: mzlab/web/mappa-feat.js, mzlab/web/mappa.js, mzlab/web/mappa-estrai.js, TP_Mine/js/37_feature_table.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from lib import open_mzfinder
EX = ROOT / "mzlab" / "web" / "esempi"
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e).split("\n")[0][:300]))
r = Run(port=8896, wd="/tmp/wd_mappa_feature")
M = "E.panels.find(q=>q.type==='map')"
STUB = """([rt, mz]) => {
  const rows = [["id"], [1, mz, rt, rt - .05, rt + .05, 1, 1000, "DETECTED", 0, "UNKNOWN"], [2, mz + 7, rt + .1, rt + .05, rt + .15, 1, 500, "FILLED", 0, "UNKNOWN"], [3, mz + 3, rt - .1, rt - .15, rt - .05, 1, 0, "UNKNOWN", 800, "DETECTED"]];
  const session = { view: async () => ({ counts: { kept: 3, rows: 3 } }), qc: async () => ({ discarded: [] }), rows: async () => rows,
    row: async () => ({ rt, rt_lo: rt - .05, rt_hi: rt + .05, cells: [], quality: null, ms2: null }), traces: async () => ({ xic: [], ms1: null, ms2: null }) };
  const host = document.createElement("div"); host.id = "ft-host-test"; host.style.cssText = "position:fixed;left:0;top:0;width:280px;height:420px;overflow:auto;background:var(--panel);z-index:5"; document.body.appendChild(host);
  window.__mounted = window.PIPET.mount(host, { session, names: ["FullScan-0min", "FullScan-30min"], gate: { ok: true, table: true }, say: String, cs: null, ppm: () => 10, pol: () => 1, formula: "", levels: null, identsOf: () => [] });
}"""
try:
    with sync_playwright() as p:
        b = p.chromium.launch(); r.b = b
        ctx = b.new_context(locale="en-US", viewport={"width": 1440, "height": 950})
        pg = ctx.new_page()
        pg.on("pageerror", lambda e: r.errs.append(("pageerror", str(e))))
        pg.add_init_script("try{localStorage.setItem('mzlab.admin','1');}catch(_){}")
        pg.goto(f"http://127.0.0.1:{r.port}/"); ready(pg)
        pg.set_input_files("#pick", [str(EX / "FullScan-0min.mzML"), str(EX / "FullScan-30min.mzML")]); wait_for_js(pg, "document.querySelectorAll('#flist input[data-k=use]').length>=2")
        pg.click("#opbtn"); ready(pg)
        pg.click("#np-map"); ready(pg)
        pg.evaluate("document.querySelectorAll('#tour-invito button').forEach(b => b.textContent.trim() === 'Not now' && b.click())")
        pg.evaluate(M + ".el.scrollIntoView({block:'center'})"); frames(pg, 3)
        rt, mz = pg.evaluate("""(() => { const m = %s._a.mat; let b = 0; for (let k = 1; k < m.v.length; k++) if (m.v[k] > m.v[b]) b = k;
          const i = Math.floor(b / m.nmz), j = b - i * m.nmz; return [m.rt0 + (i + .5) * (m.rt1 - m.rt0) / m.nrt, m.mz0 + (j + .5) * m.dmz]; })()""" % M)
        fm = lambda: pg.evaluate(f"(MAPPA.st({M}).fm || []).map(q => q.id)")
        def off_by_default():
            assert pg.evaluate(f"!{M}.el.querySelector('[data-mz=feat].on')") and pg.evaluate(f"{M}.el.querySelector('[data-mz=feat]').getAttribute('aria-pressed')") == "false"
            assert pg.evaluate("!window.mzfeat")
        step("the switch is off at the start and no table is published", off_by_default)
        open_mzfinder(pg)
        pg.evaluate(STUB, [rt, mz]); pg.wait_for_selector("#ft-host-test #ft-t tbody tr", timeout=20000)
        def published():
            assert pg.evaluate("window.mzfeat.rows.length") == 3 and pg.evaluate("window.mzfeat.names.length") == 2
        step("the table publishes its rows", published)
        def on():
            pg.evaluate(f"{M}.el.querySelector('[data-mz=feat]').click()"); frames(pg, 3)
            assert pg.evaluate("MAPPA.prefs.feat === true"), "remembered"
            wait_for_js(pg, "window.MAPFEAT != null"); frames(pg, 3)
            ids = fm(); assert sorted(ids) == [1, 2] or sorted(ids) == [1], ids   # row 3 is absent in this file; row 2 may sit outside the view
            assert 3 not in ids
        step("switch on: one marker per row present in the shown file", on)
        def click_marker():
            q = pg.evaluate(f"(()=>{{const q=MAPPA.st({M}).fm.find(q=>q.id===1);const r={M}._mz.ov.getBoundingClientRect();return [r.left+q.x,r.top+q.y]}})()")
            pg.mouse.click(q[0], q[1]); wait_for_js(pg, f"!!{M}._mz.ex"); frames(pg, 3)
            assert pg.evaluate("window.mzfeat.sel") == 1
            assert pg.evaluate("document.querySelector('#ft-host-test tr.tpt-open, #ft-host-test [aria-expanded=true]') != null"), "the row is open in the table"
            w = pg.evaluate("MAPEX.numbers(" + M + ").win"); assert w["rt0"] <= rt <= w["rt1"] and w["mz0"] <= mz <= w["mz1"], w
        step("a click on a marker opens the row and «How it is extracted» on it", click_marker)
        def from_table():
            pg.evaluate(f"MAPPA.st({M}); {M}.zoom=[{rt}-0.6,{rt}+0.6]; draw({M})"); ready(pg); frames(pg, 3)
            pg.evaluate("window.__mounted.table.open(2)"); frames(pg, 6)
            c = pg.evaluate(f"({M}._a.x0 + {M}._a.x1) / 2"); assert abs(c - (rt + .1)) < 0.05, c
        step("a row opened in the table centres the map on it", from_table)
        def other_file():
            n0 = len(fm()); assert n0 >= 1
            pg.evaluate(f"(() => {{ const e = {M}.el.querySelector('select[data-o=k]'); e.value = '1'; e.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()")
            assert pg.evaluate(f"MAPFEAT.colOf({M})") == 1, pg.evaluate(f"[{M}._a.f.file, {M}._a.f.label, {M}.k, E.files.map(f=>[f.k,f.file])]")
            assert 3 in fm() and 1 not in fm(), fm()      # row 3 is present only in the second file
            assert pg.evaluate("MAPPA.prefs.feat") is True and pg.evaluate("!!window.mzfeat")
            assert pg.evaluate(f"MAPFEAT.colOf({M})") in (0, 1)
        step("changing file keeps the switch", other_file)
        def cap():
            pg.evaluate("""(() => { const r = window.mzfeat; const big = []; for (let i = 0; i < 2000; i++) big.push({ id: 100 + i, mz: r.rows[0].mz + (i % 7) * 0.01, rt: r.rows[0].rt + (i % 11) * 0.001, lo: null, hi: null, states: ['detected', 'detected'] });
              window.mzfeat = { ...r, rows: big, total: 2000 }; window.dispatchEvent(new Event('mzfeat')); })()""")
            frames(pg, 4); n = len(fm()); assert 0 < n <= 1500, n
            v = pg.evaluate(f"(()=>{{const v=MAPFEAT.visible({M});return [v.rows.length,v.inView,v.all]}})()"); assert v[1] > v[0] == 1500 and v[2] == 2000, v
        step("thousands of rows are capped", cap)
        b.close()
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300])); r.close()
for s in steps: print(" ", s)
r.report()
