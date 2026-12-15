"""Undoing file removal restores measured spectra linked to the new chromatogram IDs."""
# covers: mzlab/web/lista-file.js
from lib import ROOT, Run, drawer, free_port, ready, sync_playwright, wait_for_js
from lib_hr import load

EX = ROOT / "mzlab" / "web" / "esempi"
SPEC = "E.panels.find(p => p.type === 'spec' && p.tab === 'full')"
SNAPSHOT = """p => {
    const d = p._a.data[0].d;
    return [E.files[p.k].file, p.level, p.r0, p.r1, Array.from(d.mz), Array.from(d.y0 || d.y)];
}"""


def linked(pg):
    wait_for_js(pg, f"{SPEC}?._a?.data?.[0]?.d?.mz?.length")
    assert pg.evaluate(f"""() => {{
        const p = {SPEC};
        return E.panels.some(c => c.id === p.link && c.type === 'chrom' && c.tab === p.tab);
    }}"""), "the spectrum lost its chromatogram"
    return pg.evaluate(f"({SNAPSHOT})({SPEC})")


run = Run(port=free_port(), wd="/tmp/wd_panel_restore_links")
try:
    with sync_playwright() as pw:
        page = run.page(pw, flow_hidden=True, viewport={"width": 1440, "height": 940})
        load(page, [EX / "FullScan-0min.mzML", EX / "FullScan-5min.mzML", EX / "MRM-Sample-0min.mzML"], wait=1600, n=3)
        ready(page)
        drawer(page)
        page.evaluate("""() => {
            fileViewDo(() => E.files.forEach(f => { f.vis = f.file !== "FullScan-5min.mzML"; }));
            setTab('full', true);
            E._grpOpen = {...E._grpOpen, full:true};
            renderFileList();
        }""")
        ready(page)
        before = linked(page)
        mrm = page.evaluate("E.panels.find(p => p.type === 'mrm').id")
        index = page.evaluate(f"{SPEC}.k")
        page.locator(f"#flst .fl[data-k='{index}'] .fl-x").click()
        for attempt in range(2):
            wait_for_js(page, f"E.files[{index}].gone && !{SPEC}")
            assert page.evaluate(f"E.panels.some(p => p.id === {mrm})")
            page.click("#np-undo")
            wait_for_js(page, f"!E.files[{index}].gone")
            ready(page)
            assert linked(page) == before
            if attempt == 0:
                page.keyboard.press("Control+y")
        # With both FullScan files visible, removing the first temporarily moves
        # its spectrum to the second. Undo must use the original source.
        page.evaluate("fileViewDo(() => E.files.forEach(f => { f.vis = true; }))")
        ready(page)
        assert linked(page) == before
        page.evaluate("removeAllFiles()")
        wait_for_js(page, "E.files.every(f => f.gone)")
        page.keyboard.press("Control+z")
        wait_for_js(page, "E.files.every(f => !f.gone)")
        ready(page)
        assert linked(page) == before
        assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
        print("PASS file removal and batch undo restore the linked measured spectrum")
finally:
    run.close()
