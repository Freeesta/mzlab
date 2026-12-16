"""Keyboard and tablet navigation in the Libraries dialog on the built site."""
from lib import Run, free_port, sync_playwright

r = Run(port=free_port(), wd="/tmp/wd_library_hub")
try:
    with sync_playwright() as pw:
        pg = r.page(pw, has_touch=True, viewport={"width": 820, "height": 1180})
        pg.wait_for_function("!!window.LIB?.open")
        pg.evaluate("LIB.open()")
        tabs = pg.locator("#libdlg [role=tab]")
        tabs.first.wait_for()
        assert tabs.count() == 3
        tabs.first.focus()
        for key, name in [("ArrowLeft", "reg"), ("Home", "spectra"), ("ArrowRight", "cont"), ("End", "reg")]:
            pg.keyboard.press(key)
            selected = pg.locator("#libdlg [role=tab][aria-selected=true]")
            assert selected.get_attribute("id") == "lib-tab-" + name
            assert selected.evaluate("b => document.activeElement === b && b.tabIndex === 0")
            assert pg.locator("#libdlg [role=tabpanel]:visible").count() == 1
            assert pg.locator("#" + selected.get_attribute("aria-controls")).is_visible()
        tabs.first.tap()
        assert pg.locator("#lib-pick").is_visible()
        assert pg.locator("#libdlg").evaluate("d => d.scrollWidth <= d.clientWidth")
        pg.keyboard.press("Escape")
        pg.locator("#libdlg").wait_for(state="hidden")
        print("  ", ("library tabs support keyboard and touch", "ok"))
finally:
    r.close()
