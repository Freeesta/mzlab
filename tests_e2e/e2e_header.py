"""Block 4 (prompt 3): header without Isotopes, (i) About, no yellow-cells sentence, example button inside box 1."""
# covers: mzlab/web/pannelli.js, mzlab/web/fondo.js
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e:
        import traceback; ln = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename.endswith("e2e_header.py")][-1]
        steps.append((name, f"FAIL line {ln}: " + str(e).split("\n")[0][:240]))
r = Run(port=8980, wd="/tmp/wd80")
try:
    with sync_playwright() as p:
        pg = r.page(p)
        def start():
            assert pg.locator("#np-iso").count() == 0 and "Isotopes" not in pg.inner_text("header")
            assert pg.locator("#guessnote").count() == 0
        step("no Isotopes in the header, no yellow-cells sentence", start)
        def info():
            b = pg.locator("button.hq[data-help=header]"); assert b.count() == 1 and b.get_attribute("title") == "About mzLab" and b.locator("svg").count() == 1 and b.inner_text().strip() == ""
            b.click(); pg.wait_for_timeout(300)
            assert pg.is_visible("#helppop") and pg.locator("#helppop .hp-t b").inner_text().strip() == "", "no title"
            ps = pg.locator("#helppop p"); assert ps.count() == 4, ps.count()
            assert "{" not in pg.inner_text("#helppop") and ps.first.inner_text() == pg.evaluate("APP_NAME") + " is a free, open-source LC-MS tool. Your files never leave your computer.", "the name of the program fills {app}"
            assert "fedecrista" not in pg.inner_text("#helppop"), "no address in the box: suggestions go through Settings > Suggest"
            # one compact build line, then the links (download, the rolling build when it is on) and the How to cite button
            assert ps.nth(1).inner_text().startswith("Version ") and "{" not in ps.nth(1).inner_text() and "commit" not in ps.nth(1).inner_text()
            assert ps.nth(1).inner_text().count("·") == 1 and ps.nth(1).get_attribute("title").startswith("Build "), ps.nth(1).inner_text()  # version and date on view, commit only in the tooltip
            assert ps.nth(2).inner_text().startswith("Research and teaching software") and ps.nth(2).locator("a").inner_text() == "Licences and legal notes"
            assert pg.locator("#helppop a").count() == 5 and pg.get_attribute("#helppop a >> nth=0", "href") == "https://github.com/mzCommons/mzlab/blob/main/LEGAL.md" and pg.get_attribute("#helppop a >> nth=1", "href") == "https://github.com/mzCommons/mzlab/discussions" and pg.get_attribute("#helppop a >> nth=2", "href") == "https://mzcommons.github.io/mzlab/docs/" and pg.inner_text("#helppop a >> nth=2") == "Documentation"
            assert pg.get_attribute("#helppop a >> nth=3", "href") == "https://github.com/mzCommons/mzlab/releases/latest"
            assert pg.get_attribute("#helppop a >> nth=4", "href") == "https://github.com/mzCommons/mzlab/releases/tag/app-prebuilt"
            assert pg.inner_text("#helppop [data-cite=text]") == "How to cite" and pg.inner_text("#helppop [data-cite=bibtex]") == "BibTeX"
            for kind, start in (("text", "Cristaudo, F. mzLab: free LC-MS analysis software"), ("bibtex", "@software{")):   # the copied text is the full reference (not only the DOI) and names the version in use
                got = pg.evaluate("kind => I18N.t('help.header.' + (kind === 'bibtex' ? 'bibtex' : 'cite') + '.text', { version: window.MZLAB_VERSION, lb: '{', rb: '}' })", kind)
                assert got.startswith(start) and "10.5281/zenodo.24946752" in got and pg.evaluate("MZLAB_VERSION") in got and "{version}" not in got and "{lb}" not in got and "{rb}" not in got, got
            q = r.b.new_page(); q.add_init_script("window.MZLAB_DESKTOP = true"); q.goto(f"http://127.0.0.1:{r.port}/"); wait_for_js(q, "window.qqReady")   # the box is built at load: the flag must be there first
            q.click("button.hq[data-help=header]"); wait_for_js(q, "!document.querySelector('#helppop').hidden")
            assert q.locator("#helppop a", has_text="Download").count() == 0 and q.locator("#helppop a").count() == 3, "inside the desktop app the box offers no download, only the legal, community and documentation links"
            q.close()
            assert "Minimum computer" not in pg.inner_text("#helppop"), "no minimum line: a notice shows only when the browser or computer is below it"
            g = pg.evaluate("(() => { const p = document.querySelector('#helppop'), q = p.querySelector('p'); return [q.getBoundingClientRect().top - p.getBoundingClientRect().top, parseFloat(getComputedStyle(p).paddingTop) + parseFloat(getComputedStyle(p).borderTopWidth)]; })()")
            assert abs(g[0] - g[1]) <= 3, ("gap above the first paragraph", g)
            pg.keyboard.press("Escape")
        step("the header info button opens the box with the mailto link", info)
        def centred():
            from PIL import Image; import io
            for scale in (1, 1.5, 2):
                pg.evaluate(f"document.body.style.zoom={scale}"); frames(pg)
                g = pg.evaluate("""(() => { const b = document.querySelector('button.hq[data-help=header]'), s = b.querySelector('svg'), R = e => { const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }; return [R(b), R(s)]; })()""")
                assert abs(g[0][0] - g[1][0]) <= 0.5 and abs(g[0][1] - g[1][1]) <= 0.5, ("the icon box is not in the middle of the button", scale, g)
            pg.evaluate("document.body.style.zoom=1"); frames(pg)
            box = pg.locator("button.hq[data-help=header]").bounding_box()
            im = Image.open(io.BytesIO(pg.screenshot(clip=box))).convert("RGB"); w, h = im.size
            bg = im.getpixel((int(w * .25), int(h * .25)))
            ink = [(x, y) for x in range(int(w * .2), int(w * .8) + 1) for y in range(int(h * .2), int(h * .8) + 1)
                   if sum(abs(a - b) for a, b in zip(im.getpixel((x, y)), bg)) > 150]
            assert ink, "no glyph drawn"
            cx = (min(x for x, _ in ink) + max(x for x, _ in ink) + 1) / 2; cy = (min(y for _, y in ink) + max(y for _, y in ink) + 1) / 2
            assert abs(cx - w / 2) <= 0.75 and abs(cy - h / 2) <= 0.75, ("the drawn glyph is off centre", cx, cy, w, h)
        step("the info glyph is centred in its button (box and drawn glyph, three zoom levels)", centred)
        def correction():
            pg.set_input_files("#pick", [mz("B_FullMass-t0"), mz("B_FullMass-t60")]); pg.wait_for_timeout(1000)
            pg.click("text=Load data"); ready(pg)
            pg.evaluate("addPanel('xic',{traces:[{id:E.seq++,mz:364.4,w:0.5,label:'m/z 364'}]})"); pg.wait_for_timeout(2000)
            pg.evaluate("document.querySelector('.pnl.xic [data-a=cpar]').click()"); pg.wait_for_timeout(200)
            b = pg.locator('.pnl.xic [data-o="corr"]'); assert b.locator("svg").count() == 1 and "Background correction" in b.get_attribute("aria-label")      # icon of the choice + the arrow; no words in the header
            assert pg.locator('.pnl.xic [data-o="bkg"]').count() == 0, "one «Background correction» button, not two"
            assert pg.locator(".pnl.xic select[data-o=corr]").count() == 0, "no longer a plain select"
            b.click(); pg.wait_for_timeout(150)
            assert pg.locator(".pnl.xic .corrm legend").all_inner_texts() == ["From a file", "From the background"], "one menu, two labelled groups"
            items = pg.locator('.pnl.xic .corrg[data-g="1"] .corri'); assert items.count() == 4 and all(items.nth(i).locator("svg").count() == 1 for i in range(items.count()))
            t = pg.inner_text('.pnl.xic .corrg[data-g="1"]'); assert "None" in t and "Background of a stretch" in t and "Background: flat window" in t and "Automatic background" in t, t
            pg.click('.pnl.xic .corri[data-c="snip"]'); pg.wait_for_timeout(800)
            assert pg.evaluate("E.panels.find(p=>p.type==='xic').fondo.mode") == "auto" and "Automatic background" in pg.get_attribute('.pnl.xic [data-o="corr"]', "aria-label")
            pg.screenshot(path=SH + "correzione.png")
        step("Correction: a drop-down with an icon and a short label for every choice", correction)
    r.close()
except Exception as e:
    steps.append(("run", "FAIL " + str(e)[:300])); r.close()
for nme, st in steps: print(("OK   " if st == "ok" else "FAIL ") + nme + ("" if st == "ok" else "  " + st))
r.report()
sys.exit(0 if all(s == "ok" for _, s in steps) else 1)
