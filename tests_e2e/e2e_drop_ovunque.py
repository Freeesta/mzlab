"""Files dragged over the window from any view: a window-wide overlay says they can be released, the drop opens them in the Data view; a file of another type gets a clear message instead."""
import sys, os, base64; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
import pathlib
sys.path.insert(0, str(ROOT / "tools")); import dati_sintetici as ds, numpy as np
D = pathlib.Path(__file__).resolve().parent / "shots" / "drop_ovunque_tmp"; D.mkdir(parents=True, exist_ok=True)
SRC = D / "Drop_all_1.mzML"; ds.full_scan(SRC, 5, np.random.default_rng(3))
B64 = base64.b64encode(SRC.read_bytes()).decode()
FAKE = "const mk = (n, b) => { const dt = new DataTransfer(); dt.items.add(new File([b ? Uint8Array.from(atob(b), c => c.charCodeAt(0)) : 'x'], n)); return dt; };"
JS = FAKE + """async ([name, b64, kind, view]) => {
    const dt = mk(name, b64), ev = t => new DragEvent(t, { dataTransfer: dt, bubbles: true, cancelable: true, clientX: 300, clientY: 300 });
    const el = document.querySelector(view) || document.body;
    el.dispatchEvent(ev('dragenter')); for (let i = 0; i < 3; i++) { el.dispatchEvent(ev('dragover')); await new Promise(r => setTimeout(r, 120)); }
    const on = !document.getElementById('drop-all').hidden, txt = document.getElementById('drop-all').textContent;
    if (kind === 'leave') { window.dispatchEvent(new DragEvent('dragleave', { dataTransfer: dt, relatedTarget: null })); }
    else el.dispatchEvent(ev('drop'));
    return { on, txt, after: !document.getElementById('drop-all').hidden };
}"""
steps = []
def step(n, f):
    try: f(); steps.append((n, "ok"))
    except Exception as e: steps.append((n, "FAIL " + " ".join(str(e).split("\n")[:6])[:400]))
r = Run(port=8966, wd="/tmp/wd_drop_ovunque")
try:
    with sync_playwright() as p:
        pg = r.page(p); pg.set_viewport_size({"width": 1300, "height": 900})
        pg.wait_for_selector("#drop", timeout=60000)
        def other():
            pg.evaluate("setView('draw')")
            assert pg.evaluate("S.view") == "draw"
            a = pg.evaluate(JS, ["Drop_all_1.mzML", B64, "leave", "body"])
            assert a["on"] and "Release" in a["txt"], a
            assert not pg.evaluate("!document.getElementById('drop-all').hidden"), "the overlay goes when the drag leaves"
        step("in the Draw view a file drag shows the overlay and it goes when the drag leaves", other)
        def bad():
            a = pg.evaluate(JS, ["notes.txt", None, "drop", "body"])
            assert a["on"] and pg.evaluate("S.view") == "draw", a
            assert "Not data files" in pg.inner_text("#drop-all") and pg.evaluate("ST.files.length") == 0
        step("a .txt dropped there is refused with a message, nothing opens", bad)
        pg.wait_for_function("() => document.getElementById('drop-all').hidden", timeout=8000)
        def good():
            pg.evaluate(JS, ["Drop_all_1.mzML", B64, "drop", "body"])
            wait_for_js(pg, "S.view === 'data' && ST.files.some(f => f.name === 'Drop_all_1.mzML')", 90000)
            assert pg.evaluate("document.getElementById('drop-all').hidden")
        step("an .mzML dropped there opens in the Data view and the overlay is gone", good)
        def nested():
            a = pg.evaluate(JS, ["Drop_all_1.mzML", B64, "leave", "#nav"])
            assert a["on"], a
        step("over the navigation bar too", nested)
        pg.evaluate("document.getElementById('drop-all').hidden = true")
finally:
    r.close()
bad = [s for s in steps if s[1] != "ok"]
for s in steps: print(s)
sys.exit(1 if bad else 0)
