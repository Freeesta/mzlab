"""A zoomed TIC keeps its original pixels. Only explicit choices add identifiers."""
# covers: mzlab/web/grafici.js, mzlab/web/pannelli.js, mzlab/web/figure-chrom.js, mzlab/web/figure-preview.js
import hashlib

from lib import ROOT, Run, frames, free_port, ready, sync_playwright, wait_for_js
from lib_hr import load


STATE = """() => {
    const p = E.panels.find(q => q.type === 'chrom'), a = p._a;
    return JSON.stringify([E.cur, E.tab, EXPORTING, UIP, p.cv.toDataURL(), a.x0, a.x1,
        E.panels.map(q => [q.id, q.type, q.link, q.src, q.zoom, q.cur, q.r0, q.r1]),
        a.sr[0].x, a.sr[0].y]);
}"""


def open_preview(pg, touch):
    button = pg.locator('.pnl.chrom:visible [data-a="dl"]:visible').first
    button.tap() if touch else button.press("Enter")
    menu = pg.locator("#ctx")
    assert menu.get_by_role("menuitem", name="Image (PNG)", exact=True).is_visible()
    item = menu.get_by_role("menuitem", name="Export figure", exact=True)
    item.tap() if touch else item.press("Enter")
    dialog = pg.locator("dialog.figure-preview")
    dialog.locator("img").wait_for()
    assert dialog.evaluate("d => d.scrollWidth <= d.clientWidth + 1")
    return dialog


def check_export(pg, touch):
    identifiers = pg.evaluate("""async () => {
        const p = E.panels.find(q => q.type === 'chrom'), a = p._a;
        const delta = (a.x1 - a.x0) / 4;
        p.zoom = [a.x0 + delta, a.x1 - delta];
        await draw(p);
        const f = E.files[p._a.sr[0].k];
        return [f.file.split('#')[0], f.label];
    }""")
    assert all(identifiers)
    frames(pg, 6)
    assert pg.evaluate("""() => {
        const p = E.panels.find(q => q.type === 'chrom');
        return p._a.x0 === p.zoom[0] && p._a.x1 === p.zoom[1] &&
          !performance.getEntriesByType('resource').some(e => e.name.endsWith('/figure-chrom.js'));
    }""")
    before = pg.evaluate(STATE)
    for action in ("cancel", "identified", "anonymous"):
        dialog = open_preview(pg, touch)
        img = dialog.locator("img")
        for field in ("file", "sample", "legend"):
            assert not dialog.locator(f"[name={field}]").is_checked()
        if action != "anonymous":
            dialog.locator("summary").click()
            for field in ("file", "sample", "legend"):
                dialog.locator(f"[name={field}]").check()
        if action == "cancel":
            pg.keyboard.press("Escape")
        else:
            if action == "anonymous":
                dialog.locator("[name=background]").select_option("transparent")
            img.wait_for()
            if action == "anonymous":
                assert img.evaluate("""img => {
                    const cv = E.panels.find(q => q.type === 'chrom').cv;
                    const c = document.createElement('canvas');
                    c.width = img.naturalWidth; c.height = img.naturalHeight;
                    const g = c.getContext('2d');
                    g.drawImage(img, 0, 0);
                    return c.toDataURL() === cv.toDataURL();
                }"""), "The anonymous PNG must preserve every pixel of the zoomed plot"
            digest = img.evaluate("""async img => Array.from(new Uint8Array(await crypto.subtle.digest(
                'SHA-256', await (await fetch(img.src)).arrayBuffer())))""")
            with pg.expect_download() as download:
                dialog.get_by_role("button", name="Save PNG").click()
            assert download.value.suggested_filename == "figure.png"
            data = download.value.path().read_bytes()
            assert hashlib.sha256(data).digest() == bytes(digest)
            for token in identifiers:
                assert (token.encode() in data) == (action == "identified")
        dialog.wait_for(state="detached")
        assert pg.evaluate(STATE) == before, "Preview changed the plot or the linked session"


def check_exclusions(pg):
    pg.evaluate("""async () => {
        const p = E.panels.find(q => q.type === 'chrom');
        const {openChromFigure} = await import('/static/figure-chrom.js');
        const {snapshotPanel, renderFigure} = await import('/static/figure-preview.js');
        function blocked(a) {
            try { openChromFigure(p, a, () => {}); }
            catch (e) { if (e.message === I18N.t('panel.dl.nodata')) return; throw e; }
            throw new Error('Unsafe frame accepted');
        }
        const previous = p._a;
        if (!previous.chromFigure()) throw new Error('No source frame');
        const labels = previous.lbls;
        previous.lbls = [{text:'private'}];
        blocked(previous);
        previous.lbls = labels;
        for (const [key, value] of Object.entries({title:'private', overlay:true, ints:[{}], anns:[{}]})) {
            const saved = p[key];
            p[key] = value;
            blocked(p._a);
            p[key] = saved;
        }
        for (const mode of ['stk', 'cas']) {
            p.mode = mode;
            await draw(p);
            p.mode = 'ovl';
            blocked(p._a);
        }
        p.anns = [{x:(p.zoom[0] + p.zoom[1]) / 2, text:'private-note'}];
        await draw(p);
        p.anns = [];
        if (!p._a.lbls.some(l => l.ann)) throw new Error('Expected an annotation on the canvas');
        blocked(p._a);
        await draw(p);
        blocked(previous);
        p.kind = 'bpc';
        await draw(p);
        if (!p._a.chromFigure?.()) throw new Error('No BPC frame');
        const snap = snapshotPanel(p);
        try {
            for (const scale of [0, 2, 3]) {
                try { await renderFigure({...snap, width:4096, height:1025}, {scale}); }
                catch (e) { if (e instanceof RangeError) continue; throw e; }
                throw new Error('Bad scale or oversized PNG accepted');
            }
        } finally { snap.release(); }
        p.anns = [{text:'private'}];
    }""")
    pg.locator('.pnl.chrom:visible [data-a="dl"]:visible').first.click()
    menu = pg.locator("#ctx")
    assert menu.get_by_role("menuitem", name="Image (PNG)", exact=True).is_visible()
    assert not menu.get_by_role("menuitem", name="Export figure", exact=True).count()
    pg.keyboard.press("Escape")


def run_case(pw, width, touch):
    r = Run(port=free_port(), wd="/tmp/wd_figure_chrom")
    try:
        pg = r.page(pw, flow_hidden=True, touch=touch, viewport={"width": width, "height": 920})
        load(pg, [ROOT / "mzlab/web/esempi/FullScan-0min.mzML"], wait=0, n=1)
        ready(pg)
        wait_for_js(pg, "E.panels.some(p => p.type === 'chrom' && p._a?.sr?.[0]?.x.length)")
        check_export(pg, touch)
        check_exclusions(pg)
        errors = [e for e in r.errs if e[0] in ("pageerror", "console.error")]
        assert not errors, errors
        print("OK", width, "zoomed TIC, preview parity, cancellation, privacy and size limits")
    finally:
        r.close()


with sync_playwright() as pw:
    run_case(pw, 1440, False)
    run_case(pw, 1024, True)
