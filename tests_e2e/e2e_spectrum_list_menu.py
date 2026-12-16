"""The list-only spectrum menu offers panel actions and restores the originating row."""
# covers: mzlab/web/spectrum-list.js
from lib import ROOT, Run, free_port, ready, stage, sync_playwright, wait_for_js

SPEC = "E.panels.find(p => p.type === 'spec' && p.tab === E.tab)"


def check_menu(page, row, keyboard):
    if keyboard:
        row.press("Shift+F10")
    else:
        row.click(button="right")
    menu = page.locator("#ctx")
    menu.locator('[data-azione="spec.disp"]').wait_for(state="visible")
    actions = menu.locator("[data-azione]").evaluate_all("""items => items.map(item => {
        const id = item.dataset.azione;
        return [id, AZIONI.get(id)?.scope];
    })""")
    assert all(scope == "panel" for _, scope in actions), actions
    if keyboard:
        assert menu.evaluate("m => m.contains(document.activeElement)")
    page.keyboard.press("Escape")
    menu.wait_for(state="hidden")
    wait_for_js(page, "document.activeElement.matches('.sl-list tbody th button')")
    assert row.evaluate("button => button === document.activeElement")
    return actions


run = Run(port=free_port(), wd="/tmp/wd_spectrum_list_menu")
try:
    with sync_playwright() as pw:
        page = run.page(pw, flow_hidden=True, viewport={"width": 1440, "height": 920})
        stage(page, [ROOT / "mzlab/web/esempi/FullScan-0min.mzML"])
        page.click("text=Load data")
        ready(page)
        wait_for_js(page, f"{SPEC}?._spectrumList && {SPEC}._a?.data?.[0]?.d?.mz?.length")
        page.evaluate(f"setActive({SPEC})")
        modes = page.locator(".sl-modes:visible")
        modes.get_by_role("button", name="List", exact=True).click()
        modes.get_by_role("button", name="Plot", exact=True).click()
        ready(page)
        assert page.evaluate(f"{SPEC}._spectrumList.mode === 'list' && {SPEC}.cv.inert")
        row = page.locator(".sl-list:visible tbody th button").nth(1)
        mouse = check_menu(page, row, False)
        assert check_menu(page, row, True) == mouse
        assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
        print("OK spectrum list panel menu, keyboard parity and focus return")
finally:
    run.close()
