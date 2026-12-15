"""Spectrum view switching, peak selection and Excel clipboard on a loaded demo scan."""
# covers: mzlab/web/spectrum-list.js, mzlab/web/spectrum-list.css, mzlab/web/tabella-picchi.js, mzlab/web/explore.js
from lib import ROOT, Run, ready, stage, sync_playwright, wait_for_js

SPEC = "E.panels.find(p => p.type === 'spec' && p.tab === E.tab)"
SNAPSHOT = """p => {
    const d = p._a.data[0].d;
    return [p.k, p.level, p.si ?? d.i0, p.zoom, Array.from(d.mz), Array.from(d.y0 || d.y)];
}"""


def switch(pg, name):
    control = pg.locator(".sl-modes:visible").get_by_role("button", name=name, exact=True)
    control.click()
    assert control.get_attribute("aria-pressed") == "true", name
    ready(pg)


def clipboard(pg, table, action, count):
    table.get_by_role("button", name=action, exact=True).click()
    wait_for_js(pg, rf"navigator.clipboard.readText().then(s => s.split('\n').length === {count + 1})")
    return [line.split("\t") for line in pg.evaluate("navigator.clipboard.readText()").splitlines()]


def check_list(pg, table):
    expected = pg.evaluate(f"TABPICCHI.indexedRows({SPEC})")
    rows = table.locator("tbody tr")
    assert rows.count() == len(expected["ix"]) > 1
    assert rows.evaluate_all("rs => rs.map(r => +r.dataset.j)") == expected["ix"]
    assert rows.evaluate_all("rs => rs.map(r => [...r.cells].map(c => c.textContent))") == expected["body"]
    first = rows.first.get_by_role("button")
    first.click()
    first.press("ArrowDown")
    selected = rows.nth(1).get_by_role("button")
    assert selected.evaluate("b => b === document.activeElement")
    assert selected.get_attribute("tabindex") == "0" and first.get_attribute("tabindex") == "-1"
    assert selected.get_attribute("aria-pressed") == "true"
    assert pg.evaluate(f"""() => {{
        const p = {SPEC}, j = {expected['ix'][1]}, mark = p._pkhi;
        return mark && !mark.hidden && Math.abs(parseFloat(mark.style.left) - p.cv.offsetLeft - p._a.X(p._a.data[0].d.mz[j])) < 1;
    }}""")
    # Drawing labels must not act like pointing at each peak in turn.
    assert pg.evaluate(f"""async () => {{
        const p = {SPEC}, list = p._spectrumList, select = list.select;
        let changes = 0;
        list.select = (...args) => {{ changes++; select(...args); }};
        try {{ await draw(p); }} finally {{ list.select = select; }}
        return changes;
    }}""") == 0, "rendering peak labels moved the selected row"
    assert selected.get_attribute("aria-pressed") == "true"
    table.get_by_role("button", name="Intensity", exact=True).click()
    assert table.locator("thead th[aria-sort=ascending]").count() == 1
    y = pg.evaluate(f"({SNAPSHOT})({SPEC})")[-1]
    order = sorted(range(rows.count()), key=lambda i: y[expected["ix"][i]])
    pasted = clipboard(pg, table, "Copy list", rows.count())
    assert pasted[0] == ["m/z", "Intensity", "Rel. (%)"]
    assert pasted[1:] == [expected["body"][i] for i in order]
    pg.evaluate(f"() => {{const p={SPEC}; p._tp.sort='int'; p._spectrumList.sync()}}")
    assert table.locator('th[aria-sort="descending"]').count() == 1
    assert rows.evaluate_all("rs => rs.map(r => +r.dataset.j)") == pg.evaluate(f"TABPICCHI.indexedRows({SPEC}).ix")
    pg.evaluate(f"() => {{const p={SPEC}; p._tp.sort='mz'; p._spectrumList.sync()}}")


def check_stacked(pg, table):
    pg.emulate_media(forced_colors="active")
    pg.mouse.move(1, 1)
    defaults = pg.evaluate(f"""() => {{
        const p = {SPEC}, {{thr, max}} = p._tp;
        p.el.style.maxWidth = "500px";
        Object.assign(p._tp, {{thr:0, max:5000}});
        p._spectrumList.sync();
        return {{thr, max}};
    }}""")
    wait_for_js(pg, f"{SPEC}.cv.clientWidth > 0 && {SPEC}.cv.clientWidth <= 500")
    assert table.evaluate("l => l.getBoundingClientRect().top >= l.parentElement.querySelector('canvas').getBoundingClientRect().bottom - 1")
    rows = table.locator("tbody tr")
    assert rows.count() > 50
    rows.first.get_by_role("button").focus()
    for key, row in (("End", rows.last), ("Home", rows.first), ("ArrowDown", rows.nth(1))):
        pg.keyboard.press(key)
        assert row.get_by_role("button").evaluate("""b => {
            const rect = b.getBoundingClientRect(), scroll = b.closest(".sl-scroll");
            return b.matches(":focus-visible") && b.getAttribute("aria-pressed") === "true"
                && getComputedStyle(b).outlineStyle !== "none"
                && rect.top >= scroll.querySelector("thead").getBoundingClientRect().bottom - 1
                && rect.bottom <= scroll.getBoundingClientRect().bottom + 1;
        }"""), key
    pg.emulate_media(forced_colors="none")
    pg.evaluate(f"""defaults => {{
        const p = {SPEC};
        p.el.style.removeProperty("max-width");
        Object.assign(p._tp, defaults);
        p._spectrumList.sync();
    }}""", defaults)


def check_all(pg, table, snapshot):
    mz, intensity = snapshot[-2:]
    peaks = sorted(((m, y) for m, y in zip(mz, intensity) if y > 0), key=lambda pair: (pair[0], -pair[1]))
    assert len(peaks) > table.locator("tbody tr").count()
    pasted = clipboard(pg, table, "Copy all peaks", len(peaks))
    assert pasted[0] == ["m/z", "Intensity", "Rel. (%)"]
    assert len(pasted) == len(peaks) + 1
    assert [float(row[0]) for row in pasted[1:]] == sorted(float(row[0]) for row in pasted[1:])
    assert max(float(row[2]) for row in pasted[1:]) == 100
    expected = pg.evaluate("peaks => peaks.map(([m, y]) => [I18N.num(m, 2), I18N.sciE(y, 5)])", peaks)
    assert [row[:2] for row in pasted[1:]] == expected


def check_restore(pg):
    switch(pg, "Both")
    # Emulate an acknowledged save from a second tab while this panel stays open.
    pg.evaluate("""async () => {
        uiSave(true);
        await nbFlight;
        const remote = await (await fetch("api/notebook")).json();
        remote.ui.panels.find(p => p.type === "chrom").note = "newer annotation";
        await fetch("api/notebook", {method:"POST", body:JSON.stringify(remote)});
    }""")
    pg.evaluate(f"TABPICCHI.open({SPEC})")
    controls = pg.locator(".tp-pop .tp-ctl")
    controls.locator('[data-f="thr"]').fill("3.5")
    controls.locator('[data-f="max"]').fill("7")
    controls.locator('[data-f="sort"]').select_option("int")
    controls.locator('[data-f="lab"]').check()
    options = pg.locator(".tp-pop .sl-options")
    options.get_by_label("Relative bars").uncheck()
    options.get_by_label("Rel. (%)").uncheck()
    options.get_by_label("Decimal comma for Excel").check()
    pg.keyboard.press("Escape")
    snapshot = pg.evaluate(f"({SNAPSHOT})({SPEC})")
    expected = pg.evaluate(f"TABPICCHI.indexedRows({SPEC}).ix")
    pg.evaluate("flushAll(); nbFlight")
    stored = pg.evaluate("fetch('api/notebook').then(r => r.json()).then(n => n.ui.panels)")
    assert next(p for p in stored if p["type"] == "chrom")["note"] == "newer annotation"
    record = next(p for p in stored if p["type"] == "spec")
    assert "spectrumView" not in record and "spectrumFilter" not in record
    saved = pg.evaluate("sp => NBP.restoreSpectrum(sp)", record)
    assert saved["spectrumFilter"] == dict(thr=3.5, max=7, sort="int", lab=True)
    assert saved["spectrumView"] == dict(mode="both", bars=False, comma=True, relative=False, delta=False, loss=False)
    pg.reload()
    wait_for_js(pg, f"typeof E !== 'undefined' && {SPEC}?._spectrumList?.mode === 'both'", 60000)
    ready(pg)
    assert pg.evaluate(f"{SPEC}.spectrumSlot") == record["spectrumSlot"]
    pg.evaluate(f"closePanelWithUndo({SPEC})")
    pg.evaluate("HISTORY.undo()")
    wait_for_js(pg, f"{SPEC}?._spectrumList?.mode === 'both'")
    ready(pg)
    listing = pg.locator(".sl-list.sl-plain:visible")
    assert listing.locator("thead th:visible").count() == 2
    assert listing.locator("tbody tr").evaluate_all("rs => rs.map(r => +r.dataset.j)") == expected
    assert listing.locator("thead th[aria-sort=descending]").count() == 1
    assert listing.locator("tbody tr").first.locator("td:visible").count() == 1
    assert pg.evaluate(f"({SNAPSHOT})({SPEC})") == snapshot
    pg.evaluate(f"TABPICCHI.open({SPEC})")
    assert controls.locator('[data-f="thr"]').input_value() == "3.5"
    assert controls.locator('[data-f="max"]').input_value() == "7"
    assert controls.locator('[data-f="sort"]').input_value() == "int"
    assert controls.locator('[data-f="lab"]').is_checked()
    assert options.get_by_label("Decimal comma for Excel").is_checked()
    pg.keyboard.press("Escape")
    # Old and malformed session records must never leave the plot inaccessible.
    malformed = dict(thr="0", max=1.5, sort="other", lab="false", pop={}, tm=1)
    for prefs, filters in ((None, None), (dict(mode="invalid", bars="false", relative=0), malformed)):
        pg.evaluate(f"""sp => {{
            closePanel({SPEC});
            const p = reopenPanel(sp);
            ctl(p); redrawAll();
        }}""", dict(saved, spectrumView=prefs, spectrumFilter=filters))
        wait_for_js(pg, f"{SPEC}?._spectrumList?.mode === 'plot'")
        assert pg.evaluate(f"!{SPEC}.cv.inert")
        pg.evaluate(f"{SPEC}._spectrumList.setMode('list')")
        assert pg.locator(".sl-list:not(.sl-plain):visible thead th:visible").count() == 3
        assert pg.evaluate(f"{SPEC}._tp") == dict(thr=2, max=50, sort="mz", lab=False, pop=None, tm=0)


def check_legacy(pg):
    pg.evaluate("""async () => {
        uiSave(true);
        await nbFlight;
        const remote = await (await fetch("api/notebook")).json();
        for (const p of remote.ui.panels) delete p.spectrumSlot;
        await fetch("api/notebook", {method:"POST", body:JSON.stringify(remote)});
    }""")
    pg.reload()
    wait_for_js(pg, f"typeof E !== 'undefined' && {SPEC}?._spectrumList", 60000)
    ready(pg)
    pg.evaluate("""async () => {
        const remote = await (await fetch("api/notebook")).json();
        if (remote.ui.panels.some(p => p.spectrumSlot)) throw Error("Unexpected migration");
        remote.ui.panels.find(p => p.type === "chrom").note = "new legacy annotation";
        await fetch("api/notebook", {method:"POST", body:JSON.stringify(remote)});
    }""")
    slot = pg.evaluate(f"{SPEC}.spectrumSlot")
    pg.evaluate("id => localStorage.setItem(NOMI.KEY('spectrumPrefs.') + id + '.view', '{')", slot)
    switch(pg, "List")
    pg.evaluate("flushAll(); nbFlight")
    assert pg.evaluate("fetch('api/notebook').then(r => r.json()).then(n => n.ui.panels.find(p => p.type === 'chrom').note)") == "new legacy annotation"
    # Denied persistent storage must not break switching or the live panel.
    assert pg.evaluate(f"""() => {{
        const write = Storage.prototype.setItem, p = {SPEC};
        try {{
            Storage.prototype.setItem = () => {{ throw new DOMException("Denied", "SecurityError"); }};
            p._spectrumList.setMode("both");
            return p._spectrumList.mode === "both" && panelRec(p).spectrumView.mode === "both"
                && !document.querySelector("dialog[open]");
        }} finally {{ Storage.prototype.setItem = write; }}
    }}""")


def check_shared_storage(pg):
    # A lightweight second tab runs the same persistence code against the same origin.
    with pg.expect_popup() as popup:
        pg.evaluate("() => { window.open(new URL('static/nomi.js', location.href)); }")
    other = popup.value
    try:
        other.wait_for_load_state()
        for script in ("nomi.js", "nb-pendiente.js"):
            other.add_script_tag(url=pg.evaluate("s => new URL('static/' + s, location.href).href", script))
        remote = pg.evaluate("fetch('api/notebook').then(r => r.json())")
        slot = pg.evaluate(f"{SPEC}.spectrumSlot")
        assert other.evaluate("""async n => {
            await NBP.legacySlots(n);
            const p = n.ui.panels.find(p => p.type === "spec");
            p.spectrumFilter = {thr:17, max:5, sort:"int", lab:false};
            NBP.rememberSpectrum(p, "filter");
            return p.spectrumSlot;
        }""", remote) == slot
        got = pg.evaluate("id => NBP.restoreSpectrum({type:'spec', spectrumSlot:id})", slot)
        assert got["spectrumView"]["mode"] == "list" and got["spectrumFilter"]["thr"] == 17
        stale = other.evaluate("id => localStorage.getItem(NOMI.KEY('spectrumPrefs.') + id + '.view')", slot)
        assert stale
        pg.evaluate("QQRESET.ask()")
        pg.click("#resetdlg [data-reset=files]")
        other.evaluate("id => NBP.rememberSpectrum({spectrumSlot:id, spectrumView:{mode:'both'}}, 'view')", slot)
        assert pg.evaluate("Object.keys(localStorage).every(k => !k.startsWith(NOMI.KEY('spectrumPrefs.')))")
        # Simulate the last write of a tab that passed its epoch check just before reset.
        assert other.evaluate("""([id, stale]) => {
            const key = NOMI.KEY("spectrumPrefs.") + id + ".view";
            localStorage.setItem(key, stale);
            try { return NBP.restoreSpectrum({type:"spec", spectrumSlot:id}).spectrumView === undefined; }
            finally { localStorage.removeItem(key); }
        }""", [slot, stale])
    finally:
        other.close()


run = Run(port=9273, wd="/tmp/wd9273")
try:
    with sync_playwright() as pw:
        page = run.page(pw, flow_hidden=True, viewport={"width": 1440, "height": 920})
        page.context.grant_permissions(["clipboard-read", "clipboard-write"])
        stage(page, [ROOT / "mzlab/web/esempi/FullScan-0min.mzML"])
        page.click("text=Load data")
        ready(page)
        wait_for_js(page, f"{SPEC}?._a?.data?.[0]?.d?.mz?.length")
        page.evaluate(f"setActive({SPEC})")
        before = page.evaluate(f"({SNAPSHOT})({SPEC})")
        switch(page, "Both")
        listing = page.locator(".sl-list:visible")
        assert page.evaluate(f"{SPEC}.cv.clientWidth > 0")
        check_list(page, listing)
        check_stacked(page, listing)
        switch(page, "List")
        assert page.evaluate(f"getComputedStyle({SPEC}.cv).visibility === 'hidden' && {SPEC}.cv.inert")
        check_all(page, listing, before)
        switch(page, "Plot")
        assert not listing.count() and page.evaluate(f"{SPEC}.cv.clientWidth > 0")
        assert page.evaluate(f"({SNAPSHOT})({SPEC})") == before
        switch(page, "List")
        first_row = listing.locator("tbody tr").first.element_handle()
        page.evaluate(f"TABPICCHI.sync({SPEC})")
        assert first_row.evaluate("row => row.isConnected"), "unchanged data rebuilt the list"
        switch(page, "Both")
        page.mouse.move(1, 1)  # Avoid hovering a new row when the scan changes.
        listing.locator("tbody tr").first.get_by_role("button").focus()
        listing.get_by_role("button", name="Copy list", exact=True).focus()
        assert page.evaluate(f"!{SPEC}._pkhi.hidden")
        initial_scan = page.evaluate(f"{SPEC}._a.data[0].d.i0")
        assert page.evaluate(f"stepScan(E.panels.find(q => q.id === {SPEC}.link), 1)")
        wait_for_js(page, f"{SPEC}._a?.data?.[0]?.d?.i0 === {SPEC}.si && {SPEC}.si !== {initial_scan}")
        ready(page)
        assert page.evaluate(f"{SPEC}._pkhi.hidden"), "stale peak marker from previous scan"
        expected = page.evaluate(f"TABPICCHI.indexedRows({SPEC})")
        current = listing.locator("tbody tr").evaluate_all("rs => rs.map(r => [+r.dataset.j, [...r.cells].map(c => c.textContent)])")
        assert dict(current) == dict(zip(expected["ix"], expected["body"])), "stale rows after a linked scan"
        check_restore(page)
        check_legacy(page)
        check_shared_storage(page)
        assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
        print("OK spectrum views, selection, numeric order, copy list and copy all peaks")
finally:
    run.close()
