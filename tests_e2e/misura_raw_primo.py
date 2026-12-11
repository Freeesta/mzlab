"""Times the first window on a maker's file in the site: from the drop to the provisional TIC drawn, to the scan read before the index drawn under it, and to the
file open (the session, with its engine TIC); and, before the index, a click at a third of the run to the scan read there. Any .raw: a synthetic one (crates/mzlab-lettori/examples/thermo_synthetic) or a file of the reference library
(tools/library.py fetch). A persistent profile (a normal window) keeps a big file's copy in OPFS. Each round reloads the page after the file was removed.
Needs the site with the readers modules (tools/prepara_sito.py).

    python3 tests_e2e/misura_raw_primo.py FILE.raw [--rounds 3] [--out run.json]"""
import argparse, json, os, shutil, statistics, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

CHROME = {"executable_path": "/opt/pw-browsers/chromium", "args": ["--headless=new"]} if os.path.isfile("/opt/pw-browsers/chromium") else {}
# every frame notes the first time the provisional TIC has points on its canvas, the provisional scan is drawn, and the session is open
WATCH = """() => { const t = window.__t = {}; const t0 = window.__t0;
  const look = () => { const now = performance.now() - t0, tp = window.TICPROV, p = tp && tp.panel();
    if (t.tic == null && p && p._a && p._a.sr && p._a.sr[0] && p._a.sr[0].x.length > 1) t.tic = now;
    if (t.scan == null && tp && tp.scan() && document.querySelector('#scanprov canvas')) { t.scan = now; t.scanK = tp.scan().k; t.scanN = tp.scan().n; }
    // then a click on the panel at a third of the run: the time to the scan there
    if (t.scan != null && t.tic != null && t.asked == null && p && !S.sess) { const s = p._a.sr[0]; t.asked = now; p.cur = s.x[Math.floor(s.x.length / 3)]; p.el.dispatchEvent(new Event('keyup')); }
    if (t.asked != null && t.click == null && tp && tp.scan() && tp.scan().k !== t.scanK) t.click = now - t.asked;
    if (t.sess == null && S.sess) t.sess = now;
    if (t.ready == null && S.sess && UPBUSY === 0 && OPENNOW.busy() === 0) { t.ready = now; return; }
    requestAnimationFrame(look); };
  requestAnimationFrame(look); }"""


def main():
    ap = argparse.ArgumentParser(); ap.add_argument("file"); ap.add_argument("--rounds", type=int, default=3); ap.add_argument("--out")
    a = ap.parse_args()
    r = Run(port=8983, wd="/tmp/wd_misura_primo"); runs = []; d = tempfile.mkdtemp(prefix="mzlab-profilo-")
    try:
        with sync_playwright() as p:
            pg = p.chromium.launch_persistent_context(d, viewport={"width": 1500, "height": 1200}, reduced_motion="reduce", **CHROME).new_page()
            pg.add_init_script("try{sessionStorage.setItem('mzlab.coiReload','1');localStorage.setItem('mzlab.tour.lr',JSON.stringify({state:'skipped'}));}catch(_){}")
            pg.goto(f"http://127.0.0.1:{r.port}/")
            for i in range(a.rounds):
                pg.reload(); wait_for_js(pg, "window.qqReady === true", 60000)
                pg.evaluate("window.__t0 = performance.now()"); pg.evaluate(WATCH)
                pg.set_input_files("#pick", [a.file])
                wait_for_js(pg, "window.__t.ready != null", 900000)
                t = {k: (round(v) if isinstance(v, float) else v) for k, v in pg.evaluate("window.__t").items()}
                runs.append(t); print(json.dumps(t), flush=True)
                pg.evaluate("removeAllFiles()"); wait_for_js(pg, "ST.files.length === 0 && UPBUSY === 0", 600000)
    finally:
        r.close(); shutil.rmtree(d, ignore_errors=True)
    med = lambda k: statistics.median([x[k] for x in runs if x.get(k) is not None]) if any(x.get(k) is not None for x in runs) else None
    out = {"file_bytes": os.path.getsize(a.file), "n": len(runs), **{k + "_ms": med(k) for k in ("tic", "scan", "click", "sess", "ready")}}
    print(json.dumps(out, indent=1))
    if a.out: open(a.out, "w").write(json.dumps({"summary": out, "runs": runs}, indent=1))


if __name__ == "__main__":
    main()
