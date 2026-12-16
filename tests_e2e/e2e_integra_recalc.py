"""Recalculate a single MRM peak through its menu without overwriting manual or uncertain results."""
# covers: mzlab/web/integra-tutti.js, mzlab/web/area-copia.js, mzlab/web/integra-originale.js
import json
import math
import sys

from lib import HERE, ROOT, Run, free_port, open_kind, ready, sync_playwright, wait_for_js
from lib_hr import load
from lib_saved import saved

sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tests"))
from synthetic_data_jagged import jagged_file

PANEL = "E.panels.find(p => p.type === 'mrm')"


def recalculate(page, window):
    rt = (window["a"] + window["b"]) / 2
    x, y = page.evaluate("""([p, rt]) => {
        const rect = p.cv.getBoundingClientRect();
        return [rect.left + p._a.X(rt), rect.top + rect.height * 0.7];
    }""", [page.evaluate_handle(PANEL), rt])
    page.mouse.click(x, y, button="right")
    menu = page.locator("#ctx")
    menu.wait_for(state="visible")
    item = menu.locator('[data-azione="int.recalculate"]')
    if not item.count() and menu.locator('[data-azione="menu.more"]').count():
        menu.locator('[data-azione="menu.more"]').press("Enter")
    item.press("Enter", timeout=5000)
    menu.wait_for(state="hidden")


def histories(page):
    return page.evaluate(f"[...{PANEL}.ints].sort((a,b) => a.a-b.a).map(i => i.peakHistory)")


def check_revision(page, sn):
    before = histories(page)
    history = before[1]
    window = history["original"]
    search = history["metadata"]["search"]
    # Ask the engine independently with the original search and the current method.
    expected = page.evaluate("""async ([p, sn, search]) => {
        PK.lrSn = sn;
        const s = p._a.sr[0];
        return JSON.parse(await QUALITA.lrAuto(s.x, s.y, ...search, INTTUTTI.engineParams(PK)));
    }""", [page.evaluate_handle(PANEL), sn, search])
    peaks = [k for k in expected["peaks"] if k["rt"] == window["rt"]]
    assert len(peaks) == 1
    peak = peaks[0]
    recalculate(page, window)
    wait_for_js(page, f"{PANEL}.ints.some(i => i.id === {window['id']} && "
                f"i.peakHistory.revisions.length === {len(history['revisions']) + 1} && Number.isFinite(i.area))")
    ready(page)
    after = histories(page)
    assert len(after) == 3 and after[::2] == before[::2]
    middle = after[1]
    assert middle["original"] == window and middle["metadata"] == history["metadata"]
    assert middle["revisions"][:-1] == history["revisions"]
    change = middle["revisions"][-1]
    assert change["action"] == "recalculate"
    meta, result = change["details"]["metadata"], change["result"]
    assert meta["method"] == expected["params"] and meta["method"]["sn"] == sn
    assert meta["search"] == search and meta["indices"] == [peak["lo"], peak["hi"]]
    assert meta["signal"] and meta["signal"] == history["metadata"]["signal"]
    assert meta["unit"] == "counts x s"
    assert result["id"] == window["id"] and result["key"] == window["key"]
    assert [result["a"], result["b"]] == [peak["t0"], peak["t1"]]
    assert result["my"] == {"a": peak["b0"], "b": peak["b1"]}
    assert result["auto"]["area"] == peak["area"] and result["auto"]["sn_min"] == sn
    assert result["area"] == peak["area_signed"] and result["below"] == peak["below"]
    live = page.evaluate(f"{PANEL}.ints.find(i => i.id === {window['id']}).area")
    assert math.isclose(live, peak["area"] - peak["below"], rel_tol=1e-9)
    page.evaluate("HISTORY.undo()")
    assert histories(page) == before
    page.evaluate("HISTORY.redo()")
    assert histories(page) == after
    ready(page)


def check_export_after_reload(page):
    expected = histories(page)
    h = expected[1]
    original = h["original"]
    saved(page)
    wait_for_js(page, """fetch('api/notebook').then(r => r.json()).then(n =>
        n.ui?.panels?.some(p => p.ints?.some(i => i.peakHistory?.revisions?.length === 3)))""")
    page.reload()
    wait_for_js(page, f"typeof E !== 'undefined' && {PANEL}?._a?.sr?.length && {PANEL}.ints.length === 3")
    ready(page)
    assert histories(page) == expected

    # Use the keyboard cursor, independent of where labels fall after reopening.
    page.evaluate("""([p, rt]) => { setActive(p); p.cur = rt; p.cv.focus({preventScroll:true}); }""",
                  [page.evaluate_handle(PANEL), original["rt"]])
    page.keyboard.press("Shift+F10")
    menu = page.locator("#ctx")
    menu.wait_for(state="visible")
    item = menu.locator('[data-azione="int.exportHistory"]:visible')
    if not item.count() and menu.locator('[data-azione="menu.more"]').count():
        menu.locator('[data-azione="menu.more"]').press("Enter")
    with page.expect_download() as download:
        item.press("Enter", timeout=5000)
    assert download.value.suggested_filename == "peak-history.json"
    text = download.value.path().read_text(encoding="utf-8")
    doc = json.loads(text)
    assert doc["format"] == "peak-history/1" and doc["source"] == h["source"]
    assert doc["id"] == original["id"] and doc["key"] == original["key"]
    assert doc["route"] == "lr" and "J_MRM-jagged" not in text
    assert len(doc["revisions"]) == len(h["revisions"]) == 3
    for row, ref in zip(doc["revisions"], h["revisions"]):
        assert (row["action"], row["at"]) == (ref["action"], ref["at"])
        if ref["action"] == "auto":
            measurement, metadata = doc["original"], doc["metadata"]
            result, method = original, h["metadata"]
        else:
            assert ref["action"] == "recalculate"
            measurement, metadata = row["result"], row["details"]["metadata"]
            result, method = ref["result"], ref["details"]["metadata"]
        for key in ("a", "b", "rt", "area", "below", "auto", "my"):
            assert measurement[key] == result[key], key
        for key in ("engine", "method", "indices", "signal", "noise", "unit", "search", "checks"):
            assert metadata[key] == method[key], key
        assert "file" not in metadata and not {"x", "y"} & measurement.keys()


def check_refusals(page):
    page.evaluate("""async p => {
        const it = [...p.ints].sort((a,b) => a.a-b.a)[1], index = p.ints.indexOf(it);
        const engine = QUALITA.lrAuto, trace = p._a.sr[0], first = trace.y[0];
        const refuse = async (item, expected) => {
            const snapshot = JSON.stringify(p.ints), undo = HISTORY.stack.v.length;
            const status = await INTTUTTI.recalculateLr(p, item);
            if (status !== expected || JSON.stringify(p.ints) !== snapshot || HISTORY.stack.v.length !== undo)
                throw Error('Expected refusal ' + expected + ', got ' + status);
        };
        try {
            const manual = INTORIGINAL.commitEdit(it, {...it, my:{...it.my, a:it.my.a+1}}, it.peakHistory.source);
            p.ints[index] = manual;
            await refuse(manual, 'protected');
            p.ints[index] = it;
            QUALITA.lrAuto = async (...args) => {
                const response = JSON.parse(await engine(...args));
                const hit = response.peaks.find(k => k.rt === it.peakHistory.original.rt);
                if (!hit) throw Error('No apex to duplicate');
                response.peaks.push({...hit});
                return JSON.stringify(response);
            };
            await refuse(it, 'ambiguous');
            QUALITA.lrAuto = async (...args) => {
                const reply = await engine(...args);
                trace.y[0] = first + 1;
                return reply;
            };
            await refuse(it, 'stale');
        } finally {
            QUALITA.lrAuto = engine;
            trace.y[0] = first;
            p.ints[index] = it;
        }
    }""", page.evaluate_handle(PANEL))


run = Run(port=free_port(), wd="/tmp/wd_integra_recalc")
try:
    with sync_playwright() as pw:
        page = run.page(pw, viewport={"width": 1280, "height": 800})
        folder = HERE / "shots" / "integra_recalc_tmp"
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
        initial = page.evaluate("PK.lrSn")
        check_revision(page, initial)
        check_revision(page, 4 if initial != 4 else 5)
        check_refusals(page)
        check_export_after_reload(page)
        print("OK original and both recalculations in the downloaded history after reload")
        assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
        print("OK MRM recalculation, engine parity, undo/redo and protected, ambiguous or stale inputs")
finally:
    run.close()
