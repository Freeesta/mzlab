"""The sample table has one compact row for adding files, including touch and keyboard targets."""
# covers: mzlab/web/app-landing.css
from lib import Run, frames, free_port, sync_playwright


def check_row(pg, width, height, touch):
    pg.set_viewport_size({"width": width, "height": height})
    frames(pg, 3)
    for selector in ("#demobtn", "#dlrow", "#reader-formats"):
        assert not pg.is_visible(selector), (selector, width)
    row, title, browse, folder = [pg.locator(q).bounding_box() for q in ("#dropwrap", "#drop b", "#drop u", "#cartpick")]
    assert row["height"] <= 68, (width, row)
    assert abs(title["y"] - browse["y"]) < 4, (width, title, browse)
    assert title["x"] < browse["x"] < folder["x"], (width, title, browse, folder)
    assert folder["height"] >= (44 if touch else 24)
    assert folder["x"] + folder["width"] <= min(width, row["x"] + row["width"]) + 1
    assert pg.evaluate("""() => {
        const r = document.querySelector('#dropwrap').getBoundingClientRect();
        return [r.left + 7, r.right - 7].every(x => document.elementFromPoint(x, r.top + r.height / 2)?.id === 'drop');
    }""")


r = Run(port=free_port(), wd="/tmp/wd_sample_compact")
try:
    with sync_playwright() as p:
        for touch in (False, True):
            pg = r.page(p, service_workers="block", touch=touch, viewport={"width": 1180, "height": 820})
            pg.wait_for_function("window.qqReady")
            pg.wait_for_selector("#demobtn")
            for count in (1, 3):
                pg.evaluate("""n => {
                    ST.files = Array.from({length:n}, (_,i) => ({
                        name: 'Trial_' + i + '.mzML', size: 1000, use: true, kind: 'full',
                        type: 'sample', time: i, hr: true, hr_profile: false, spectrum_mode: 'centroid', polarity: 'pos'
                    }));
                    renderFiles();
                    syncWork(true);
                }""", count)
                pg.wait_for_selector("#wtable")
                if touch and count == 3:
                    # A wider Linux fallback used to push Open folder onto a second row.
                    pg.locator("#dropwrap *").evaluate_all("""els => {
                        for (const el of els) el.style.fontFamily = '"DejaVu Sans", sans-serif';
                    }""")
                for width, height in ([(1180, 820), (820, 1180)] if touch else [(1440, 900), (1280, 800)]):
                    check_row(pg, width, height, touch)
            with pg.expect_file_chooser() as picker:
                if touch:
                    pg.locator("#dropwrap").tap(position={"x": 7, "y": 12})
                else:
                    pg.locator("#drop").press("Enter")
            assert picker.value.element.get_attribute("id") == "pick"
            pg.evaluate("() => { ST.files = []; renderFiles(); syncWork(true); }")
            pg.wait_for_selector("#wtable", state="hidden")
            pg.wait_for_selector("#demobtn")
            pg.close()
            r.b.close()
finally:
    r.close()
r.report()
