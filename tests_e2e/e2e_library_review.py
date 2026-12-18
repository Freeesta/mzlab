"""Review one library candidate locally and export a snapshot without altering another match."""
# covers: mzlab/web/libreria-review.js, mzlab/web/libreria-finestra.js
import json
from pathlib import Path

from playwright.sync_api import sync_playwright

WEB = Path(__file__).resolve().parents[1] / "mzlab" / "web"


def exercise(pg):
    # A local, secure origin with no server or requests to library providers.
    pg.route("**/*", lambda route: route.fulfill(content_type="text/html", body="<main></main>"))
    pg.goto("http://localhost/")
    pg.evaluate("window.I18N = {add(_, m){this.labels=m}, t(k){return this.labels[k]}}")
    pg.add_script_tag(content=(WEB / "lang/en/library-review.js").read_text())
    pg.add_script_tag(type="module", content=(WEB / "libreria-review.js").read_text() + "\nwindow.bindReview = reviewButton;")
    pg.evaluate("window.LIVELLI = {thresholds: () => ({entropy: 0.75})}")
    pg.wait_for_function("!!window.bindReview")
    pg.evaluate("""() => {
      const view = {q:{peaks:[[100,2]], f:{file:"test.mzML"}, sid:7, rt:1.5, pol:1},
        st:{lv:{proposed:"2"}, decided:"3", prec:202, v:5, frag:0.01, sel:{k:"id"}}, ctx:{}, d:{open:true}};
      const rs = ["A","B"].map(accession => ({accession, name:"Same name", lib:"Test", shared:3, ent:0.89, mz:[100], it:[1]}));
      view.st.res = {results: rs};
      for (const r of rs) bindReview(document.querySelector("main"), view, r);
    }""")
    buttons = pg.locator("[data-review=open]")
    buttons.first.click()
    pg.locator("dialog textarea").fill("=1+2\tline\nnext")
    pg.locator("dialog select").select_option("reviewed")
    pg.get_by_role("button", name="Save").click()
    buttons.last.click()
    assert pg.locator("dialog textarea").input_value() == ""
    pg.keyboard.press("Escape")
    buttons.first.click()
    assert pg.locator("dialog select").input_value() == "reviewed"
    for fmt in ("JSON", "TSV"):
        with pg.expect_download() as download:
            pg.get_by_role("button", name=fmt).click()
        text = download.value.path().read_text()
        if fmt == "JSON":
            data = json.loads(text)
            assert data["scan"] == 7 and data["accession"] == "A" and data["version"] is None
            assert data["shared"] == 3 and data["thresholds"] == {"entropy": 0.75} and data["proposedLevel"] == "2" and data["decidedLevel"] == "3" and data["rank"] == 1 and data["candidates"] == 2 and data["tiedWith"] == 1 and data["tiedIds"] == "B" and data["note"] == "=1+2\tline\nnext"
        else:
            assert len(text.splitlines()) == 2 and "'=1+2 line next" in text
    pg.locator("dialog textarea").fill("Revised")
    pg.get_by_role("button", name="Save").click()
    buttons.first.click()
    assert pg.locator("dialog textarea").input_value() == "Revised"


if __name__ == "__main__":
    with sync_playwright() as driver:
        browser = driver.chromium.launch()
        try:
            exercise(browser.new_page())
        finally:
            browser.close()
    print("OK local review, edit, separate accessions and JSON/TSV")
