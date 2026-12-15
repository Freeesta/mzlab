"""Empty average windows must not borrow a scan outside their bounds."""
# covers: mzlab/web/eventi.js, mzlab/web/picchi.js, mzlab/web/explore.js
from pathlib import Path
import tempfile

from lib import Run, frames, free_port, ready, stage, sync_playwright, wait_for_js
import dati_sintetici as ds


def fixtures(root):
    times, values = [1, 2, 9, 10], [100., 300., 500., 700.]
    for stem, mass, level in [('positive', 145.5, 1), ('negative', 193.5, 1), ('products', 80.5, 2)]:
        path = root / (stem + '.mzML')
        specs = [ds._spec(i, rt, [mass], [values[i]], level=level, neg=stem == 'negative',
                          prec=200. if level == 2 else None, ce=10 if level == 2 else None)
                 for i, rt in enumerate(times)]
        ds._write(path, specs, [ds._chrom(0, "TIC", times, values), ds._chrom(1, "BPC", times, values)])
        yield path


CHROM = "E.panels.find(q => q.tab === 'full' && q.type === 'chrom')"
SPEC = f"E.panels.find(q => q.type === 'spec' && q.link === {CHROM}?.id)"
EMPTY = f"""(s => s?.r0 === 4 && s.r1 === 6 && !s._a && s._say === I18N.t('spec.noScan'))({SPEC})"""


def check(pg):
    assert pg.evaluate("""async () => {
        const f = E.files.find(f => f.file === 'products.mzML');
        const wrong = await getSpec(f.k, .9, 2.1, 1, "");
        const d = await getSpec(f.k, .9, 2.1, 2, "");
        return [wrong.scans, d.scans, Array.from(d.mz), Array.from(d.y)];
    }""") == [0, 2, [80.5], [200]]
    for name, mass in [('positive', 145.5), ('negative', 193.5)]:
        pg.evaluate("""name => {
            const f = E.files.find(f => f.file === name + '.mzML');
            E.cur = f.k; E.files.forEach(q => q.vis = q === f); redrawAll();
        }""", name)
        ready(pg)
        data = pg.evaluate(f"""async () => {{
            const c = {CHROM}, k = E.cur;
            const wrong = await getSpec(k, .9, 2.1, 2, "");
            c.sel = [.9, 2.1];
            AZIONI.run('chrom.avgSel', {{view:'chrom', p:c, x:1.5, k, a:c._a}});
            const s = {SPEC};
            await drawSpec(s);
            const d = s._a.data[0].d;
            return [wrong.scans, s.level, d.scans, Array.from(d.mz), Array.from(d.y0 || d.y)];
        }}""")
        assert data == [0, 1, 2, [mass], [200]], (name, data)

    # Drag across the gap on the chromatogram, updating its existing linked spectrum.
    pg.evaluate(f"{CHROM}.el.scrollIntoView({{block:'start'}})")
    frames(pg, 3)
    x0, x1, y = pg.evaluate(f"""() => {{
        const c = {CHROM}, b = c.cv.getBoundingClientRect();
        return [b.left + c._a.X(4), b.left + c._a.X(6), b.top + b.height / 2];
    }}""")
    pg.mouse.move(x0, y)
    pg.mouse.down()
    pg.mouse.move(x1, y, steps=6)
    pg.mouse.up()
    wait_for_js(pg, f"""(s => !s._a && s._say === I18N.t('spec.noScan') &&
        s.r0 > 3 && s.r1 < 7 && s.r0 === {CHROM}.sel?.[0] && s.r1 === {CHROM}.sel?.[1])({SPEC})""")

    pg.evaluate(f"""() => {{
        const c = {CHROM};
        c.sel = [4, 6];
        AZIONI.run('chrom.avgSel', {{view:'chrom', p:c, x:5, k:E.cur, a:c._a}});
    }}""")
    wait_for_js(pg, EMPTY)
    pg.evaluate(f"closePanelWithUndo({SPEC})")
    pg.evaluate("HISTORY.undo()")
    wait_for_js(pg, EMPTY)
    pg.evaluate("uiSave(true); nbFlight")
    pg.reload()
    wait_for_js(pg, f"typeof E !== 'undefined' && {EMPTY}", 60000)
    ready(pg)

    # A single click in the same gap still finds the nearest scan and preserves zoom.
    pg.evaluate(f"""() => {{
        {SPEC}.zoom = [190, 195];
        pushLinked({CHROM}, 4.9999, 5.0001, E.cur, true);
    }}""")
    wait_for_js(pg, f"{SPEC}?._a?.data?.[0]?.d.scans === 1")
    assert pg.evaluate(f"""() => {{
        const s = {SPEC}, d = s._a.data[0].d;
        return [s.r0 < 2 && s.r1 > 2, s.zoom, d.mz[0], (d.y0 || d.y)[0]];
    }}""") == [True, [190, 195], 193.5, 300]


with tempfile.TemporaryDirectory() as temp:
    r = Run(port=free_port(), wd=temp + '/wd')
    try:
        with sync_playwright() as pw:
            pg = r.page(pw, flow_hidden=True, viewport={"width": 1440, "height": 920})
            stage(pg, list(fixtures(Path(temp))))
            pg.click("text=Load data")
            ready(pg)
            pg.evaluate("setTab('full', true)")
            ready(pg)
            check(pg)
            assert not [x for x in r.errs if x[0] == 'pageerror'], r.errs
    finally:
        r.close()
