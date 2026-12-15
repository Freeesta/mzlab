"""Adding a spectrum from an MRM tab must use a file that has scans."""
# covers: mzlab/web/pannelli.js, mzlab/web/eventi.js, mzlab/web/explore.js
from lib import ROOT, Run, ready, sync_playwright, wait_for_js
from lib_hr import load

EX = ROOT / "mzlab" / "web" / "esempi"
files = [EX / "MRM-Sample-0min.mzML", EX / "FullScan-0min.mzML"]
r = Run()
try:
    with sync_playwright() as pw:
        for index in (1, 0):
            pg = r.page(pw, flow_hidden=True, touch=not index, viewport={"width": 1440 if index else 768, "height": 940 if index else 1024})
            try:
                load(pg, files if index else files[::-1], wait=1600, n=2)
                ready(pg)
                pg.evaluate("() => { soloFile(E.files.find(f => f.kind === 'mrm')); setTab('mrm', true); }")
                wait_for_js(pg, "E.tab === 'mrm' && vis().length > 0")
                assert pg.evaluate("E.files.map(f => f.kind).indexOf('full')") == index
                def add_spectrum():
                    selector = "#np-spec"
                    if pg.is_visible("#np-add-panel"):
                        pg.click("#np-add-panel")
                        selector = "#stmenu [data-cmd=spec]"
                    (pg.click if index else pg.tap)(selector)

                count = pg.evaluate("E.panels.length")
                add_spectrum()
                assert pg.evaluate("document.querySelector('#qnote')?.textContent === I18N.t('ctl.selectScans')")
                assert pg.evaluate("E.panels.length") == count, "Do not silently pick an unticked file"
                pg.evaluate("() => { fileViewDo(() => { E.files.find(f => f.kind === 'full').vis = true; }); setTab('mrm', true); }")
                wait_for_js(pg, "E.tab === 'mrm' && E.files.every(f => f.vis)")
                before = pg.evaluate("E.panels.map(p => p.id)")
                add_spectrum()
                wait_for_js(pg, "E.tab === 'full' && E.active?.type === 'spec'")
                got = pg.evaluate("() => [E.active.tab, E.active.k, E.active.level, E.active.id]")
                assert got[:3] == ["full", index, 1] and got[3] not in before, got
                assert pg.evaluate("E.panels.some(p => p.tab === 'mrm' && p.type === 'mrm')")
                # A new empty panel cannot invent a spectrum from an MRM transition.
                # Undo and redo must also preserve the existing measured spectrum.
                measured = "E.panels.find(p => p.type === 'spec' && p._a?.data?.[0]?.d?.mz?.length)"
                wait_for_js(pg, f"{measured}?._spectrumList")
                assert not pg.evaluate("E.active._a?.data?.length")
                pg.evaluate(f"{measured}._spectrumList.setMode('list')")
                snapshot = "p => [p.level, p.k, p.link, Array.from(p._a.data[0].d.mz), Array.from(p._a.data[0].d.y)]"
                spectrum = pg.evaluate(f"({snapshot})({measured})")
                pg.evaluate("HISTORY.undo()")
                assert pg.evaluate("E.panels.map(p => p.id)") == before
                pg.evaluate("HISTORY.redo()")
                ready(pg)
                restored = pg.evaluate("ids => E.panels.filter(p => !ids.includes(p.id)).map(p => [p.type, p.k, p.level])", before)
                assert restored == [["spec", index, 1]]
                assert pg.evaluate(f"{measured}._spectrumList.mode") == "list"
                assert pg.evaluate(f"({snapshot})({measured})") == spectrum
                assert pg.evaluate("E.panels.some(p => p.tab === 'mrm' && p.type === 'mrm')")
                assert not [e for e in r.errs if e[0] == "pageerror"], r.errs
                print("PASS mixed spectrum, full scan at", index)
            finally:
                r.b.close()
finally:
    r.close()
