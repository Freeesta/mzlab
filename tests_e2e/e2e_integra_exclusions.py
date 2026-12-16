"""Integration exclusions survive undo and notebook reload without becoming measured rows."""
# covers: mzlab/web/picchi.js, mzlab/web/history.js, mzlab/web/explore.js, mzlab/web/integra-originale.js
import sys

from lib import HERE, ROOT, Run, free_port, open_kind, ready, sync_playwright, wait_for_js
from lib_hr import load
from lib_saved import saved

sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tests"))
from synthetic_data_jagged import jagged_file

PANEL = "E.panels.find(p => p.type === 'mrm')"


def exclude_middle(page):
    # Exercise the state operation directly. A normal delete does not create an exclusion.
    return page.evaluate("""p => {
        const it = [...p.ints].sort((a,b) => a.a - b.a)[1];
        const e = INTORIGINAL.exclusion(it, E.files[it.k].sha256, {gesture:'exclude'});
        pushIh(p);
        p.intExclusions = [e];
        p.ints = p.ints.filter(i => i !== it);
        draw(p);
        return e;
    }""", page.evaluate_handle(PANEL))


def check_snapshot(page):
    page.evaluate("""p => {
        const e = p.intExclusions[0], w = e.windows[0];
        const read = entries => panelRec({...p, intExclusions:entries}, true).intExclusions || [];
        const bad = [null, {}, {...e,source:'0'.repeat(64)}, {...e,windows:[]}, {...e,windows:[null]},
            {...e,windows:[w,{...w,ion:'other'}]}, {...e,windows:[{...w,b:w.a}]},
            {...e,windows:[{...w,a:NaN}]}, {...e,windows:[{...w,k:w.k+1}]}];
        if (read({}).length || read([...bad,e]).length !== 1) throw Error('Invalid exclusion admitted');
        const old = {...w, k:17, key:w.key.replace(/^m[|][0-9]+[|]/,'m|17|'), y:[1,2]};
        const [restored] = read([{...e, windows:[old], x:[1,2], details:{y:[1,2]}}]);
        const [v] = restored.windows;
        if (v.k !== w.k || v.key !== w.key || 'y' in v || 'x' in restored || 'y' in restored.details)
            throw Error('Stale slot or sampled signal in exclusion');
        const files = E.files;
        try {
            E.files = [...files, {...files[w.k]}];
            if (read([e]).length) throw Error('Duplicate source accepted');
            E.files = files.map(f => ({...f, gone:true}));
            if (read([e]).length) throw Error('Removed source accepted');
        } finally { E.files = files; }
    }""", page.evaluate_handle(PANEL))


def check_reload(page, exclusion):
    saved(page)
    wait_for_js(page, "fetch('api/notebook').then(r=>r.json()).then(n=>n.ui?.panels?.some(p=>p.intExclusions?.length===1))")
    page.reload()
    wait_for_js(page, f"typeof E !== 'undefined' && {PANEL}?._a?.sr?.length", timeout=60000)
    ready(page)
    assert page.evaluate(f"{PANEL}.intExclusions") == [exclusion]
    assert page.evaluate(f"{PANEL}.ints.length") == 2
    page.evaluate("loadScript('m:integra-tutti.js')")
    page.evaluate(f"INTTUTTI.run({PANEL})")
    assert page.evaluate(f"{PANEL}.ints.length") == 2, "Automatic integration recovered the excluded peak"
    # Positive control: the same run must find the omitted peak without the exclusion.
    page.evaluate(f"{PANEL}.intExclusions = []")
    page.evaluate(f"INTTUTTI.run({PANEL})")
    assert page.evaluate(f"{PANEL}.ints.length") == 3


run = Run(port=free_port(), wd="/tmp/wd_integra_exclusions")
try:
    with sync_playwright() as pw:
        page = run.page(pw, viewport={"width": 1280, "height": 800})
        folder = HERE / "shots" / "integra_exclusions_tmp"
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / "J_MRM-jagged.mzML"
        jagged_file(path)
        load(page, [path], 4000, 1)
        open_kind(page, "mrm")
        ready(page)
        wait_for_js(page, f"{PANEL}?._a?.sr?.length")
        page.evaluate("loadScript('m:integra-tutti.js')")
        page.evaluate(f"INTTUTTI.run({PANEL})")
        wait_for_js(page, f"{PANEL}.ints.length === 3 && {PANEL}.ints.every(i => Number.isFinite(i.area))")
        exclusion = exclude_middle(page)
        assert len(exclusion["windows"]) == 2
        check_snapshot(page)
        page.evaluate("HISTORY.undo()")
        assert page.evaluate(f"{PANEL}.ints.length === 3 && !{PANEL}.intExclusions?.length")
        page.evaluate("HISTORY.redo()")
        assert page.evaluate(f"{PANEL}.intExclusions") == [exclusion]
        assert page.evaluate(f"{PANEL}.ints.length") == 2
        print("OK exclusion validation, compact snapshots and one-step undo/redo")
        check_reload(page, exclusion)
        assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
        print("OK notebook reload and automatic integration with and without the exclusion")
finally:
    run.close()
