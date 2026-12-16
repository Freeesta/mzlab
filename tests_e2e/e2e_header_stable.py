"""A number in a panel header that changes while the cursor moves must not move the controls beside it (time, NL of the scan)."""
# covers: mzlab/web/app.css, mzlab/web/banco.js
from lib import ROOT, Run, frames, ready, stage, sync_playwright, wait_for_js

HEADER = """() => Object.fromEntries(E.panels.map(p => [p.id, {
    rtl: p.el.querySelector(".rtl")?.textContent ?? null,
    nl: p.el.querySelector(".bnl")?.textContent ?? null,
    lefts: [...p.el.querySelectorAll(".hd button, .hd select, .hd input")].filter(e => e.offsetParent).map(e => Math.round(e.getBoundingClientRect().left * 10) / 10)
}]))"""

run = Run(port=9277, wd="/tmp/wd9277")
try:
    with sync_playwright() as pw:
        page = run.page(pw, flow_hidden=True, viewport={"width": 1440, "height": 920})
        stage(page, [ROOT / "mzlab/web/esempi/HRMS-0min.mzML"])
        page.click("text=Load data")
        ready(page)
        wait_for_js(page, "E.panels.some(p => p.type === 'spec' && p.link != null && p._a?.data?.[0]?.d?.mz?.length)")
        box = page.evaluate("(() => { const r = E.panels.find(p => p.type === 'chrom').cv.getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; })()")
        prev = None      # the header parts that load late (lens buttons, menus) come first: the baseline is the settled header
        for _ in range(40):
            frames(page, 3); cur = page.evaluate("() => JSON.stringify(E.panels.map(p => [...p.el.querySelectorAll('.hd button, .hd select, .hd input')].filter(e => e.offsetParent).length))")
            if cur == prev: break
            prev = cur
        seen, first = set(), None
        for fraction in (0.12, 0.3, 0.45, 0.6, 0.8, 0.2):
            page.mouse.click(box[0] + box[2] * fraction, box[1] + box[3] * 0.5)
            ready(page)
            now = page.evaluate(HEADER)
            spec = next(v for v in now.values() if v["nl"])
            seen.add((spec["rtl"], spec["nl"]))
            first = first or {}
            for pid, head in now.items():      # the panel that shows a scan header (time and NL); a panel without one yet (an empty MS2) is not compared
                if not head["nl"]: continue
                first.setdefault(pid, head)
                assert head["lefts"] == first[pid]["lefts"], f"panel {pid}: controls moved {first[pid]['lefts']} -> {head['lefts']} at {spec['rtl']} / {spec['nl']}"
        assert page.evaluate("() => [...document.querySelectorAll('.pnl .bnl, .pnl .rtl')].every(e => getComputedStyle(e).fontVariantNumeric === 'tabular-nums')"), "the digits of the header numbers are tabular"
        assert len({t for t, _ in seen}) > 2 and len({n for _, n in seen}) > 2, f"the cursor did not change the numbers: {seen}"
        assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
        print("OK header controls stay put while time and NL change")
finally:
    run.close()
