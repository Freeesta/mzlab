"""A shared time cursor drives a second detector's linked spectrum and respects held views."""
# covers: mzlab/web/scroll.js, mzlab/web/pannelli.js
import os
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

sys.path.insert(0, str(ROOT / "tools"))
import wiff_riferimento as wr


def pair(folder):
    # The mass of the only stick encodes its scan index. Both clocks sample every 3 s.
    writer = wr.Writer()
    times = [i * 0.05 for i in range(80)]
    scans = [("scan", [(100 + i, 50 + i)], i * 3000.0, 50.0 + i) for i in range(len(times))]
    rows = [[10 + i + (80 if j == 60 else 0) for j in range(201)] for i in range(len(times))]
    writer.sample(1, scans, {"Experiment0/ExperimentHeader": wr.header(15, 30.0)},
                  dad=(times, 200.0, 1.0, rows))
    writer.save(folder, "sync")


def pick(pg, detector, rt, touch):
    pos = pg.evaluate("""([key,rt]) => {
      const p=window[key];
      return {x:p._a.X(rt),y:M.t + (p._a.H - M.t - M.b) * 0.6};
    }""", [detector, rt])
    cv = pg.locator(f'canvas[data-sync="{detector}"]')
    if touch:
        cv.tap(position=pos)
    else:
        cv.click(position=pos)


r = Run(port=free_port(), wd="/tmp/wd_detector_sync")
try:
    with tempfile.TemporaryDirectory() as folder, sync_playwright() as p:
        pair(Path(folder))
        pg = r.page(p, touch=True, viewport={"width": 1440, "height": 900})
        pg.set_input_files("#pick", [str(Path(folder) / f"sync.wiff{s}") for s in ("", ".scan")])
        pg.click("text=Load data")
        ready(pg)
        pg.evaluate("""async () => {
          window._tic = E.panels.find(q => q.type === 'chrom' && q.tab === 'full');
          window._mass = newSpec(_tic,0.19,0.21,0);
          window._dad = addPanel('chrom',{tab:'full',kind:'pda',pdaDelay:0.1,pdaAlign:true});
          await _dad.ready;
          window._uv = await uvOpen(_dad,0,0.2,0.2,'menu');
          _tic.cv.dataset.sync = '_tic';
          _dad.cv.dataset.sync = '_dad';
        }""")
        ready(pg)
        wait_for_js(pg, "_uv?._a?.uvd && _mass._a?.data?.length && _dad._a?.sr?.length")
        assert pg.evaluate("_mass.link === _tic.id && _uv.link === _dad.id && DISP.pdaShift(_dad) === 0.1")
        # A spectrum control refresh can run between a click and the line's async redraw.
        assert pg.evaluate("""() => {
          const previous = _tic.cur;
          _tic.cur = 0.75;
          numberPanels();
          const kept = _tic.cur === 0.75;
          _tic.cur = previous;
          return kept;
        }""")
        for width, height, touch, rt in [(1440, 900, False, 1), (1280, 800, False, 2),
                                         (1024, 768, True, 1.5), (820, 1180, True, 2.5)]:
            pg.set_viewport_size({"width": width, "height": height})
            ready(pg)
            pick(pg, "_tic", rt, touch)
            wait_for_js(pg, f"Math.abs(_tic.cur - {rt}) < 0.025 && _tic.cur === _dad.cur && "
                        f"Math.abs(_uv._a?.uvd?.rt - {rt - 0.1}) < 0.025")
            pick(pg, "_dad", rt + 0.5, touch)
            target = wr.expected_scan([(100 + round((rt + 0.5) * 20), 1)])[0][0]
            wait_for_js(pg, f"_tic.cur === _dad.cur && Math.abs(_mass._a?.data?.[0]?.d.mz[0] - {target}) < 0.01")
            assert pg.evaluate("document.documentElement.scrollWidth <= innerWidth")
        print("MS to DAD with a single delay, DAD to MS by measured stick, desktop and tablet OK")
        pg.evaluate("setActive(_tic); _tic.cv.focus(); _uv.zoom = [240,280]")
        pg.keyboard.press("ArrowRight")
        wait_for_js(pg, "Math.abs(_uv._a?.uvd?.rt - 2.95) < 0.025")
        assert pg.evaluate("_uv.zoom[0] === 240 && _uv.zoom[1] === 280")
        pg.evaluate("_dad.tl = false; _tic.cur = 1; cursorLine(_tic)")
        frames(pg, 3)
        assert pg.evaluate("Math.abs(_dad.cur - 3.05) < 0.025 && Math.abs(_uv._a.uvd.rt - 2.95) < 0.025")
        pg.evaluate("_dad.tl = true; spLinkFreeze(_uv); _tic.cur = 2; cursorLine(_tic)")
        frames(pg, 3)
        assert pg.evaluate("_dad.cur === 2 && _uv.link == null && Math.abs(_uv._a.uvd.rt - 2.95) < 0.025")
        print("Keyboard walk, spectrum zoom, unlinked trace and frozen UV spectrum OK")
finally:
    r.close()
r.report()
