"""Mixed DDA profiles retain file and level precision when the HR preferences change."""
# covers: mzlab/web/hr.js, mzlab/web/picchi.js, mzlab/web/dda.js, mzlab/web/settings.js
import math

from lib import Run, free_port, ready, stage, sync_playwright, wait_for_js
from lib_hr import synth


def check_pair(page, instrument, decimals, ppm):
    # Pin the linked survey to the requested acquisition. Let DDA resolve the
    # product scan and its parent. Both panels must use their own level.
    assert page.evaluate("""async instrument => {
        const f = E.files.find(q => q.lv === 1 && q.file.includes(instrument));
        const survey = E.panels.find(p => p.tab === E.tab && p.type === 'spec' && p.level === 1);
        const product = E.panels.find(p => p.dda === survey.id);
        E.cur = f.k;
        f.vis = true;
        Object.assign(survey, {k:f.k, kSet:true, all:false});
        const scans = await DDA.get(f.k);
        return DDA.selectMs2(product, scans.sid[0], {zoom:false});
    }""", instrument)
    wait_for_js(page, """[1,2].every(level => E.panels.some(p => p.tab === E.tab && p.type === 'spec'
        && p.level === level && p._a?.data?.[0]?.d?.mz?.length && p._a.data[0].f.k === p.k))""")
    ready(page)
    rows = page.evaluate("""instrument => [1,2].map(level => {
        const p = E.panels.find(q => q.tab === E.tab && q.type === 'spec' && q.level === level);
        const f = p._a.data[0].f;
        const part = E.files.find(q => q.lv === level && q.file.includes(instrument));
        const ion = {mz:305.0702, ion:true};
        const profile = HR.prof(f, level);
        return {
            source:f.file, digits:p._a.dec, hr:p._a.hrp, label:HR.fmt(f,level,ion.mz),
            tolerance:profile.tol, unit:profile.unit,
            window:HR.xicArgs(part,ion), explicit:HR.xicArgs(part,{...ion,wda:0.25})
        };
    })""", instrument)
    for level, row in enumerate(rows, 1):
        trap = instrument == "Fusion" and level == 2
        digits = 2 if trap else decimals
        assert instrument in row["source"], row
        assert row["hr"] is not trap and row["digits"] == digits, row
        assert row["label"] == f"{305.0702:.{digits}f}", row
        assert (row["tolerance"], row["unit"]) == ((0.5, "Da") if trap else (ppm, "ppm")), row
        center, half = row["window"]
        assert center == (305.3 if trap else 305.0702), row
        assert math.isclose(half, 0.5 if trap else 305.0702 * ppm / 1e6), row
        assert row["explicit"] == [305.0702, 0.25], row


run = Run(port=free_port(), wd="/tmp/wd_panel_mixed_precision")
try:
    with sync_playwright() as pw:
        page = run.page(pw, flow_hidden=True, viewport={"width": 1440, "height": 900})
        folder = synth("panel_mixed_precision")
        stage(page, [folder / f"HR_DDA-{name}-t30.mzML" for name in ("Fusion", "Exploris")])
        page.click("text=Load data")
        wait_for_js(page, "E.files.length === 4", timeout=90000)
        page.evaluate("setTab('full')")
        ready(page)
        check_pair(page, "Exploris", 4, 5)
        check_pair(page, "Fusion", 4, 5)
        page.click("#np-set")
        for selector, value in (("#uip-ppm", "8"), ("#uip-hdec", "5")):
            page.fill(selector, value)
            page.press(selector, "Tab")
        page.keyboard.press("Escape")
        ready(page)
        check_pair(page, "Fusion", 5, 8)
        check_pair(page, "Exploris", 5, 8)
        assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
        print("OK Fusion and Exploris MS1/MS2 precision, XIC tolerances and explicit Da windows")
finally:
    run.close()
