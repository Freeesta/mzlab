"""Draw sections, including canvas entry points and keyboard and touch navigation."""
# covers: mzlab/web/disegno-riquadri.js, mzlab/web/app-data-toolbar.css
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from lib import Run, free_port, sync_playwright, wait_for_js


def has_graph_engine():
    """The molecule part needs the .wasm grafo (tools/build_feat_wasm.sh); the e2e site of a pull request does not have it, the full site does."""
    manifest = Path(__file__).resolve().parents[1] / "site" / "static" / "wasm-feat" / "manifest.json"
    return manifest.exists() and "grafo" in json.loads(manifest.read_text(encoding="utf-8"))


def selected(page, name):
    tab = page.locator("#draw-sections [aria-selected=true]")
    assert tab.count() == 1 and tab.get_attribute("id") == "draw-" + name
    panel = page.locator("#v-draw aside [role=tabpanel]:visible")
    assert panel.count() == 1 and panel.get_attribute("id") == tab.get_attribute("aria-controls")
    assert panel.get_attribute("aria-labelledby") == tab.get_attribute("id")
    assert page.locator("#draw-sections [tabindex='0']").count() == 1
    for selector in ("#ex-smi", "#lb-card", "#ex-open", "#ed-grp"):
        assert page.is_visible(selector), selector


def exercise(page, touch):
    page.click("#nav [data-v=draw]")
    wait_for_js(page, "window.TPDraw?.ready() && document.querySelector('#chk-card .rq-tg')", 60000)
    if page.evaluate("document.querySelector('#v-draw').classList.contains('noside')"):
        page.click("#sb-toggle")
        page.locator("#draw-sections").wait_for(state="visible")
    selected(page, "structure")
    tabs = page.locator("#draw-sections")
    assert tabs.evaluate("t => t.scrollWidth <= t.clientWidth"), tabs.inner_text()
    if touch:
        page.locator("#draw-fragments").tap()
        selected(page, "fragments")
        assert page.is_visible("#cut-line")
        page.locator("#draw-scheme").tap()
    else:
        page.focus("#draw-structure")
        for key, name in [("ArrowRight", "fragments"), ("End", "scheme"), ("Home", "structure"), ("ArrowLeft", "scheme")]:
            page.keyboard.press(key)
            selected(page, name)
            assert page.evaluate("document.activeElement.id") == "draw-" + name
    selected(page, "scheme")
    assert page.is_visible("#mech-arrow") and not page.is_visible("#cut-line")
    page.evaluate("document.dispatchEvent(new CustomEvent('mzlab-card-open', {detail: document.querySelector('#chk-card')}))")
    selected(page, "structure")
    assert page.is_visible("#chk-card-b")
    tool = page.frame_locator("#kframe").locator('[data-tp="bond-cuts"]')
    tool.click()
    wait_for_js(page, "document.querySelector('#cut-line').getAttribute('aria-pressed') === 'true'")
    selected(page, "fragments")
    assert page.is_visible("#cut-line")
    page.click("#draw-scheme")
    assert not page.is_visible("#cut-layer")
    page.click("#mech-arrow")
    assert page.is_visible("#mech-layer")
    page.click("#draw-structure")
    assert not page.is_visible("#mech-layer")
    if page.viewport_size["width"] >= 1024:
        assert page.locator("#v-draw aside").bounding_box()["x"] < page.locator("#kframe").bounding_box()["x"]
        assert page.locator("#ex-smi").bounding_box()["width"] >= 130
    if page.viewport_size["width"] == 1440:
        if has_graph_engine(): molecule(page)
        else: print("SKIP molecule summary: site/static/wasm-feat has no grafo module")


def molecule(page):
    page.fill("#ex-smi", "Aspirin")
    page.press("#ex-smi", "Enter")
    page.locator("#ds-ions").wait_for(state="visible", timeout=30000)
    assert page.inner_text("#ds-name").lower() == "aspirin"
    assert page.text_content("#ds-formula") == "C9H8O4"
    assert page.inner_text("#ds-mass") == "180.0423 Da"
    assert [page.inner_text("#ds-" + sign) for sign in ("pos", "neg")] == ["181.0495", "179.0350"]
    page.select_option("#ds-precision", "0")
    assert page.inner_text("#ds-mass") == "180 Da" and page.input_value("#lb-dec") == "0"
    page.select_option("#ds-precision", "4")
    page.click("#ds-copy")
    page.locator("#ctx [data-row]").first.wait_for(state="visible")
    assert "SMILES" in page.inner_text("#ctx")
    page.keyboard.press("Escape")
    page.click("#draw-fragments")
    page.evaluate("""() => {
        window.drawTest = document.querySelector('#kframe').contentWindow.ketcher;
        const editor = drawTest.editor;
        editor.selection({bonds: [[...editor.struct().bonds.keys()][0]]});
    }""")
    page.locator("#ds-products strong").first.wait_for(state="visible", timeout=15000)
    assert page.locator("#ds-products strong").count() == 2
    assert page.evaluate("drawTest.editor.struct().atoms.size") == 13
    page.click("#ds-all")
    page.get_by_text("Bond cleavages", exact=True).first.wait_for(state="visible")
    page.keyboard.press("Escape")
    page.click("#draw-structure")
    page.click("#draw-fragments")
    if not page.is_visible("#cut-line"):
        page.click("#cut-card .rq-tg")
    before = page.evaluate("drawTest.editor.struct().bonds.size")
    page.click("#ds-apply", timeout=6000)
    page.wait_for_function("n => drawTest.editor.struct().bonds.size === n - 1", arg=before, timeout=6000)
    page.evaluate("TPDraw.undo()")
    page.wait_for_function("n => drawTest.editor.struct().bonds.size === n", arg=before, timeout=6000)
    page.click("#draw-structure")
    page.evaluate("drawTest.setMolecule('CCO.CC')")
    page.locator("#draw-summary").wait_for(state="hidden")



with sync_playwright() as pw:
    for width, height in [(1440, 900), (1280, 800), (1024, 768), (768, 1024)]:
        with TemporaryDirectory() as tmp:
            run = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
            try:
                touch = width <= 1024
                page = run.page(pw, draw_cards=True, touch=touch, viewport={"width": width, "height": height})
                exercise(page, touch)
                assert not [e for e in run.errs if e[0] == "pageerror"], run.errs
                print("OK Draw sections", width, height)
            finally:
                run.close()
