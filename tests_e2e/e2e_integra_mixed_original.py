"""MRM originals follow each source through a notebook containing a legacy peak."""
# covers: mzlab/web/integra-tutti.js, mzlab/web/integra-originale.js, mzlab/web/integra-confronto.js, mzlab/web/explore.js
import hashlib
import math
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from lib import ROOT, Run, free_port, open_kind, ready, sync_playwright, wait_for_js
from lib_hr import load
from lib_saved import saved

sys.path.insert(0, str(ROOT / "tools"))
from dati_sintetici import _chrom, _write
from synthetic_data_jagged import trace

PANEL = "E.panels.find(p => p.type === 'mrm')"


def sample(path, scale):
    # Identical transition and retention times. Only the signal identifies the two acquisitions.
    t, y, _ = trace("singles", 3)
    t[1::2] += 0.003
    y[44] = 0  # A dip under the baseline on the flank of the first isolated peak.
    y *= scale
    cid = "SRM SIC Q1=300.1 Q3=150.1 sample=1 period=1 experiment=1 transition=0 ce=20 name=isolated"
    pol = '<cvParam cvRef="MS" accession="MS:1000130" name="positive scan" value=""/>'
    _write(path, [], [_chrom(0, "TIC", t, y), _chrom(1, cid, t, y, pol)])
    return hashlib.sha256(path.read_bytes()).hexdigest()


def histories(page):
    return page.evaluate(f"{PANEL}.ints.map(i => [i.id, i.peakHistory]).sort((a,b) => a[0]-b[0])")


def check_originals(page, hashes):
    rows = page.evaluate("""async p => Promise.all(p._a.sr.map(async s => {
        const {x0,x1} = p._a;
        const ref = JSON.parse(await QUALITA.lrAuto(s.x, s.y, x0, x1, INTTUTTI.engineParams(PK)));
        const items = p.ints.filter(i => i.key === s.key).sort((a,b) => a.a-b.a);
        return {source:E.files[s.k].sha256, ion:s.ion, key:s.key, k:s.k, t:Array.from(s.x), ref, items};
    }))""", page.evaluate_handle(PANEL))
    assert {row["source"] for row in rows} == hashes
    assert rows[0]["ion"] == rows[1]["ion"] and rows[0]["key"] != rows[1]["key"]
    assert rows[0]["t"] == rows[1]["t"]
    for row in rows:
        times = row["t"]
        assert len({round(b-a, 5) for a, b in zip(times, times[1:])}) > 1
        peaks = row["ref"]["peaks"]
        assert len(peaks) == len(row["items"]) == 4
        assert all(a["hi"] < b["lo"] for a, b in zip(peaks, peaks[1:]))
        assert any(q["below"] > 0 for q in peaks)
        for it, q in zip(row["items"], peaks):
            h = it["peakHistory"]
            o, m = h["original"], h["metadata"]
            assert h["source"] == row["source"] and h["route"] == "lr"
            assert [o[k] for k in ("key", "ion", "k")] == [row["key"], row["ion"], row["k"]]
            assert m["method"] == row["ref"]["params"] and m["unit"] == "counts x s"
            assert m["indices"] == [q["lo"], q["hi"]]
            assert [o["a"], o["b"], o["rt"]] == [q["t0"], q["t1"], q["rt"]]
            assert o["my"] == {"a": q["b0"], "b": q["b1"]}
            assert [o["area"], o["below"], o["auto"]["area"]] == [q["area_signed"], q["below"], q["area"]]
            assert math.isclose(it["area"], q["area_signed"], rel_tol=1e-6)
    a, b = [row["items"][0]["peakHistory"]["original"] for row in rows]
    assert a["rt"] == b["rt"] and a["area"] != b["area"]
    return a, b


def check_reopen(page, target, legacy):
    # Keep the old interval and automatic fields, but simulate a notebook predating peakHistory.
    page.evaluate("loadScript('noise-info.js')")
    page.evaluate("""([p,id,legacy]) => {
        delete p.ints.find(i => i.id === legacy).peakHistory;
        NOISEINFO.pick(p, p.ints.find(i => i.id === id), [0.1, 0.2]);
    }""", [page.evaluate_handle(PANEL), target["id"], legacy["id"]])
    before = histories(page)
    saved(page)
    wait_for_js(page, """fetch('api/notebook').then(r => r.json()).then(n => n.ui?.panels?.some(p =>
        p.type === 'mrm' && p.ints.length === 8 && p.ints.filter(i => i.peakHistory).length === 7 &&
        p.ints.some(i => i.nz?.z?.[0] === 0.1)))""")
    page.reload()
    wait_for_js(page, f"typeof E !== 'undefined' && {PANEL}?._a?.sr?.length === 2", timeout=60000)
    ready(page)
    assert histories(page) == before
    page.evaluate("Promise.all([loadScript('m:integra-confronto.js'), loadScript('m:integra-originale.js')])")
    page.evaluate("""async ([p,id,legacy]) => {
        const old = p.ints.find(i => i.id === legacy), it = p.ints.find(i => i.id === id);
        const own = E.files[it.k].sha256, other = E.files[old.k].sha256;
        if (it.nz?.z?.[0] !== 0.1 || INTORIGINAL.originalOf(it, other) || INTORIGINAL.originalOf(old, other))
            throw Error("Invalid source or legacy original");
        if (await INTCMP.restore(p, old)) throw Error("Restored an invented original");
        if (!INTORIGINAL.originalOf(it, own) || !await INTCMP.restore(p, it)) throw Error("Missing original");
    }""", [page.evaluate_handle(PANEL), target["id"], legacy["id"]])
    after = histories(page)
    assert [v for v in after if v[0] != target["id"]] == [v for v in before if v[0] != target["id"]]
    h = dict(after)[target["id"]]
    assert h["original"] == target and h["revisions"][-1]["action"] == "restore"
    ready(page)
    for expected in (target, legacy):
        live = page.evaluate(f"{PANEL}.ints.find(i => i.id === {expected['id']})")
        assert not live.get("nz")
        for key in ("a", "b", "key", "ion", "my", "auto"):
            assert live[key] == expected[key], key
        assert math.isclose(live["area"], expected["area"], rel_tol=1e-6)


with TemporaryDirectory() as tmp:
    files = [Path(tmp) / f"Mixed-{i}.mzML" for i in (1, 2)]
    sources = {sample(path, i) for i, path in enumerate(files, 1)}
    run = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            page = run.page(pw)
            load(page, files, 4000, 2)
            open_kind(page, "mrm")
            page.evaluate("E.files.forEach(f => f.vis = true); syncBrowse(); redrawAll()")
            ready(page)
            wait_for_js(page, f"{PANEL}?._a?.sr?.length === 2")
            page.evaluate("loadScript('m:integra-tutti.js')")
            page.evaluate(f"INTTUTTI.run({PANEL})")
            wait_for_js(page, f"{PANEL}.ints.every(i => Number.isFinite(i.area))")
            check_reopen(page, *check_originals(page, sources))
            assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
            print("OK isolated MRM originals on irregular RT, source identity, legacy reload and restore")
    finally:
        run.close()
