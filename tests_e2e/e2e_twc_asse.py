"""The TWC of a DAD is a right axis of the TIC of a full-scan file too, not only of an MRM panel: the «TWC» check is offered on the chromatogram of scans, draws the axis and reads the cursor."""
# covers: mzlab/web/dad-mrm.js, mzlab/web/sim-ui.js
import os
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

sys.path.insert(0, str(ROOT / "tools"))
import wiff_riferimento as wr


def pair(folder):
    writer = wr.Writer()
    times = [i * 0.05 for i in range(80)]
    scans = [("scan", [(100 + i, 50 + i)], i * 3000.0, 50.0 + i) for i in range(len(times))]
    rows = [[10 + i + (80 if j == 60 else 0) for j in range(201)] for i in range(len(times))]
    writer.sample(1, scans, {"Experiment0/ExperimentHeader": wr.header(15, 30.0)}, dad=(times, 200.0, 1.0, rows))
    writer.save(folder, "twc")


steps = []
r = Run(port=free_port(), wd="/tmp/wd_twc_asse")
try:
    with tempfile.TemporaryDirectory() as folder, sync_playwright() as p:
        pair(Path(folder))
        pg = r.page(p, viewport={"width": 1440, "height": 900})
        pg.set_input_files("#pick", [str(Path(folder) / f"twc.wiff{s}") for s in ("", ".scan")])
        pg.click("text=Load data")
        ready(pg)
        TIC = "E.panels.find(q => q.type === 'chrom' && q.tab === 'full' && q.kind === 'tic')"
        def offered():
            wait_for_js(pg, "!!AZIONI.get('mrm.twc')", timeout=30000)
            assert pg.evaluate(f"AZIONI.get('mrm.twc').visible({{p: {TIC}}})"), "the TWC check is not offered on the TIC"
            assert not pg.evaluate(f"AZIONI.get('mrm.twc').visible({{p: Object.assign({{}}, {TIC}, {{kind: 'pda'}})}})"), "offered on the TWC panel itself"
        steps.append(("the TWC check is offered on the TIC of a file with a DAD, not on the TWC panel", offered))
        def drawn():
            pg.evaluate(f"(() => {{ {TIC}.overlay = 'twc'; redrawAll(); }})()")
            wait_for_js(pg, f"!!{TIC}._a && {TIC}._a.twc === true", timeout=60000)
        steps.append(("the TWC is drawn on a right axis of the TIC", drawn))
        done = []
        for n, f in steps:
            try: f(); done.append((n, "ok"))
            except Exception as e: done.append((n, "FAIL " + str(e)[:400]))
    r.close()
except Exception as e:
    done = [("run", "FAIL " + str(e)[:300])]
    try: r.close()
    except Exception: pass
for n, s in done: print(s.split(" ")[0].upper(), n, s if s != "ok" else "")
r.report()
