"""Draw > Copy as. The selected fragment and the entire molecule have different
formulas, masses and identifiers. Mock only the clipboard at the MIME boundary.
Also check the charged selection, rejection and the optional PNG command."""
# covers: mzlab/web/disegno-copia.js, mzlab/web/draw.js
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

r = Run(port=free_port(), wd="/tmp/wd_menu_copia")
try:
    with sync_playwright() as p:
        pg = r.page(p, touch=True, viewport={"width": 1440, "height": 900})
        pg.click("#nav [data-v=draw]")
        pg.wait_for_function("window.TPDraw && TPDraw.ready()", timeout=60000)
        pg.evaluate("""() => {
          window._editor = document.querySelector('#kframe').contentWindow.ketcher;
          window._written = []; window._notes = []; window._deny = false;
          window.toast = text => _notes.push(text);
          window.clipboardCopy = async parts => {
            if (_deny) throw new DOMException('Denied', 'NotAllowedError');
            for (const [mime, value] of Object.entries(parts)) {
              const data = await value;
              const payload = typeof data === 'string' ? data :
                [data.type, data.size, [...new Uint8Array(await data.slice(0, 8).arrayBuffer())]];
              _written.push([mime, payload]);
            }
          };
          return _editor.addFragment('CCO');
        }""")
        wait_for_js(pg, "!_editor.editor.struct().isBlank()")
        pg.select_option("#lb-dec", "4", force=True)

        def open_copy(part):
            pg.evaluate("""part => {
              const ids = [..._editor.editor.struct().bonds.keys()];
              _editor.editor.selection(part ? {bonds:[ids[0]]} : null);
              const d = document.querySelector('#kframe').contentDocument;
              d.body.dispatchEvent(new d.defaultView.MouseEvent('contextmenu', {
                bubbles:true, cancelable:true, clientX:180, clientY:120
              }));
            }""", part)
            row = pg.locator("#ctx [data-row=copy-values]")
            row.wait_for(state="visible", timeout=15000)
            assert ("fragment" if part else "drawing") in row.inner_text().lower()
            if part:
                row.tap()
                assert pg.locator("#ctx [data-back]").is_visible()
            else:
                row.focus()
                pg.keyboard.press("ArrowRight")
            pg.locator("#ctx [data-row=copy-formula]").wait_for(state="visible")
            assert row.get_attribute("aria-expanded") == "true"

        def copy(which, part=False, denied=False):
            open_copy(part)
            pg.evaluate("v => { _written.length = _notes.length = 0; _deny = v; }", denied)
            entry = pg.locator(f"#ctx [data-row=copy-{which}]")
            if part:
                entry.tap()
            else:
                entry.click()
            wait_for_js(pg, "_notes.length > 0", timeout=15000)
            assert pg.locator("#ctx").is_hidden()
            written, notes = pg.evaluate("[_written, _notes]")
            expected = pg.evaluate("I18N.t('draw.copy.fail')" if denied else "I18N.t('draw.copy.done')")
            assert notes == [expected], notes
            if denied:
                assert not written, written
                return None
            assert len(written) == 1, written
            mime, data = written[0]
            assert mime == ("image/png" if which == "image" else "text/plain"), mime
            return data

        assert copy("formula") == "C2H6O"
        assert copy("mass") == "46.0419"
        assert copy("smiles") == "CCO"
        assert copy("inchi").startswith("InChI=1S/C2H6O/")
        assert copy("inchikey") == "LFQSCWFLJHTTHZ-UHFFFAOYSA-N"
        print("Whole drawing, neutral mass, SMILES, InChI and InChIKey OK")
        pg.set_viewport_size({"width": 1024, "height": 768})
        assert copy("formula", True) == "C2H6"
        assert copy("mass", True) == "30.0470"
        assert copy("smiles", True) == "CC"
        assert copy("inchi", True).startswith("InChI=1S/C2H6/")
        assert copy("inchikey", True) == "OTMSDBZUPAUEDD-UHFFFAOYSA-N"
        copy("smiles", True, denied=True)
        print("Fragment, open valences filled by the engine and denied clipboard OK")
        if pg.evaluate("typeof ClipboardItem==='function' && typeof navigator.clipboard?.write==='function' && (!ClipboardItem.supports || ClipboardItem.supports('image/png'))"):
            mime, size, signature = copy("image", True)
            assert mime == "image/png" and size > 100, (mime, size)
            assert signature == [137, 80, 78, 71, 13, 10, 26, 10], signature
            copy("image", True, denied=True)
            print("Fragment PNG and denied image write OK")
        pg.select_option("#lb-dec", "nominal", force=True)
        assert copy("mass", True) == "30"
        pg.select_option("#lb-dec", "4", force=True)
        pg.evaluate("() => _editor.setMolecule('[NH4+]')")
        assert copy("formula") == "H4N+"
        assert copy("mass") == "18.0338"
        print("Charged formula and m/z OK")
finally:
    r.close()
r.report()
