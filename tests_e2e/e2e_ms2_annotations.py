"""MS² right-click groups reuse the library, formula, ruler and export commands."""
# covers: mzlab/web/spettro.js, mzlab/web/panel-menu.js
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from lib_hr import load, synth

r = Run(port=free_port(), wd="/tmp/wd_ms2_annotations")
try:
    with sync_playwright() as p:
        pg = r.page(p, flow_hidden=True, viewport={"width": 1440, "height": 900})
        load(pg, [synth("ms2_annotations") / "HR_DDA-Exploris-t30.mzML"], 4000, 2)
        pg.evaluate("setTab('full')")
        ready(pg)
        pg.evaluate("""async () => {
          await loadScript('panel-menu.js');
          const ms1 = E.panels.find(p => p.type === 'spec' && p.level === 1);
          const d = await DDA.get(ms1.k);
          window._product = E.panels.find(p => p.type === 'spec' && p.level === 2);
          await DDA.selectMs2(_product, d.sid[0]);
        }""")
        wait_for_js(pg, "window.MENUSUB && _product._a?.data?.[0]?.d.mz.length")
        pg.evaluate("""() => {
          window._spectrumMenu = (level=2, has=true) => {
            const p = level === 2 ? _product : E.panels.find(p => p.type === 'spec' && p.level === 1);
            const a = p._a, m = has ? a.data[0].d.mz[0] : null;
            const lab = has ? m.toFixed(mzd(p, level)) : '…';
            const e = {clientX:80, clientY:60, preventDefault(){}};
            const entries = AZIONI.forContext({view:'spec', p, a, has, m, lab, e, px:80, py:60, pol:1});
            menu(e, entries);
            return [...document.querySelectorAll('#ctx > [data-azione]')].map(x => x.dataset.azione);
          };
        }""")

        def item(key):
            return pg.locator(f'#ctx [data-azione="{key}"]')

        def enter(key):
            row = item(key)
            row.focus()
            pg.keyboard.press("ArrowRight")
            assert row.get_attribute("aria-expanded") == "true"

        ids = pg.evaluate("_spectrumMenu(1)")
        assert "menu.ms2Formulas" not in ids and "menu.ms2Losses" not in ids, ids
        ids = pg.evaluate("_spectrumMenu(2, false)")
        assert "menu.ms2Losses" not in ids, ids
        ids = pg.evaluate("_spectrumMenu()")
        assert ids[:3] == ["spec.lib", "menu.ms2Formulas", "menu.ms2Losses"], ids
        assert "panel.dl" in ids and len(ids) <= 12
        assert item("spec.lib").inner_text() == pg.evaluate("I18N.t('ctx.libWhat')")
        assert item("spec.lib").evaluate("""e => {
          const ref = document.createElement('span');
          ref.innerHTML = AZIONI_ICONE.svg(AZIONI.get('spec.lib').iconKey);
          return e.querySelector('.ic svg').isEqualNode(ref.firstElementChild);
        }""")
        print("MS² grouped menu, library action and unchanged MS¹ menu OK")
        enter("menu.ms2Formulas")
        assert item("spec.generate").is_visible() and item("spec.iso").is_visible()
        pg.keyboard.press("Escape")
        assert item("menu.ms2Formulas").evaluate("e => document.activeElement === e")
        enter("menu.more")
        assert item("spec.copy").is_visible() and item("spec.xic").get_attribute("data-key") == "X"
        pg.keyboard.press("ArrowLeft")
        enter("menu.ms2Losses")
        assert item("spec.measure").inner_text().startswith("Measure from m/z ")
        pg.keyboard.press("Enter")
        wait_for_js(pg, "_product.meas?.ref === _product._a.data[0].d.mz[0]")
        pg.evaluate("measClick(_product, _product._a.data[0].d.mz[1])")
        ready(pg)
        print("Keyboard navigation and picked peak reference OK")
        pg.set_viewport_size({"width": 1024, "height": 768})
        pg.evaluate("_spectrumMenu()")
        enter("menu.ms2Losses")
        labels = item("spec.measure").all_inner_texts()
        assert len(labels) == 3 and "neutral losses" in labels[1], labels
        pg.keyboard.press("Escape")
        assert item("panel.dl").inner_text() == "Export…"
        item("panel.dl").click()
        wait_for_js(pg, "!document.querySelector('#ctx').hidden && /mgf/i.test(document.querySelector('#ctx').innerText)")
        print("Measurement lookup and Export menu OK")
finally:
    r.close()
r.report()
