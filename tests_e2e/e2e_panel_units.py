"""Switch detector on one chromatogram. Mass windows must never become wavelength bands or vice versa."""
# covers: mzlab/web/pannelli.js, mzlab/web/eventi.js, mzlab/web/xic-bordi.js, mzlab/web/canali.js
from pathlib import Path
from tempfile import TemporaryDirectory

from lib import ROOT, Run, free_port, ready, stage, sync_playwright, wait_for_js

CH = "E.panels.find(p => p.type === 'chrom' && p.tab === E.tab)"
DEMO = ROOT / "mzlab/web/esempi/FullScan-10min.mzML"


def activate(locator, touch):
    if touch:
        locator.tap()
    else:
        locator.click()


def ranges(panel, touch, unit):
    button = panel.locator("[data-a=cpar]")
    if not button.is_visible():
        activate(panel.locator("[data-a=more]"), touch)
    activate(button, touch)
    pop = panel.locator(".cpop")
    pop.wait_for(state="visible")
    band = pop.locator("label:has([data-o=mz0])")
    text = " ".join(band.inner_text().split())
    assert text == ("λ from to nm" if unit == "nm" else "m/z from to"), text
    rt = pop.locator("label:has([data-o=rt0])")
    assert " ".join(rt.inner_text().split()) == "RT from to min"
    fields = [band.locator(f"input[data-o=mz{i}]") for i in (0, 1)]
    for field in fields:
        assert field.is_visible() and field.is_editable()
        assert field.input_value() == "", (unit, field.input_value())
        assert field.evaluate("""el => {
            const b = el.getBoundingClientRect();
            return b.left >= 0 && b.right <= innerWidth && b.top >= 0 && b.bottom <= innerHeight;
        }"""), (unit, field.bounding_box())
    return fields


def apply_range(page, panel, touch, unit, low, high):
    before = page.evaluate(f"Array.from({CH}._a.sr[0].y)")
    left, right = ranges(panel, touch, unit)
    activate(left, touch)
    left.fill(str(low))
    activate(right, touch)
    right.fill(str(high))
    right.press("Enter")
    wait_for_js(page, f"{CH}.mz0 === {low} && {CH}.mz1 === {high}")
    ready(page)
    assert [float(field.input_value()) for field in (left, right)] == [low, high]
    after = page.evaluate(f"Array.from({CH}._a.sr[0].y)")
    assert after and after != before, f"{unit} range left the plotted signal unchanged"


def switch(page, panel, touch, kind):
    activate(panel.locator("[data-o=kind]"), touch)
    menu = panel.locator(".can-pop")
    item = "[data-kind=pda]" if kind == "pda" else "[data-group=tic]"
    activate(menu.locator(item), touch)
    wait_for_js(page, f"{CH}.kind === '{kind}' && {CH}._a?.sr?.length")
    ready(page)
    assert page.evaluate(f"[{CH}.mz0, {CH}.mz1]") == [None, None], kind
    if menu.is_visible():
        activate(panel.locator("[data-o=kind]"), touch)
        menu.wait_for(state="hidden")


def check(page, touch):
    stage(page, [DEMO])
    page.click("text=Load data")
    ready(page)
    wait_for_js(page, f"{CH}?._a?.sr?.length")
    panel = page.locator("#dpanels .pnl.chrom:visible").first
    if touch and panel.evaluate("""p => {
        const b = p.getBoundingClientRect();
        return !p.contains(document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2));
    }"""):
        page.locator("#sb-toggle").tap()
        ready(page)
    apply_range(page, panel, touch, "m/z", 363, 365)
    switch(page, panel, touch, "pda")
    apply_range(page, panel, touch, "nm", 222, 226)
    switch(page, panel, touch, "tic")
    ranges(panel, touch, "m/z")


with sync_playwright() as pw:
    for width, height in [(1440, 900), (1024, 768), (768, 1024)]:
        with TemporaryDirectory() as tmp:
            run = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
            try:
                touch = width <= 1024
                page = run.page(pw, touch=touch, viewport={"width": width, "height": height})
                check(page, touch)
                assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
                print("OK detector-specific ranges and units", width, height)
            finally:
                run.close()
