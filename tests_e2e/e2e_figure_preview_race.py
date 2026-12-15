"""Delay real PNG encoding and decoding while removing identifiers or reopening the preview."""
# covers: mzlab/web/figure-preview.js
from lib import Run, frames, free_port, sync_playwright, wait_for_js


SETUP = """async () => {
    const {openFigure} = await import('/static/figure-preview.js');
    const cv = document.createElement('canvas');
    cv.width = 381; cv.height = 123;
    cv.getContext('2d').fillRect(20, 10, 2, 90);
    const labels = {file:'private-file', sample:'private-sample'};
    const saved = [], pending = {};
    let pause;
    const encode = HTMLCanvasElement.prototype.toBlob;
    HTMLCanvasElement.prototype.toBlob = function(cb, ...args) {
        if (pause !== 'encode' || this.width !== cv.width) return encode.call(this, cb, ...args);
        pause = null;
        encode.call(this, blob => { pending.encode = () => cb(blob); }, ...args);
    };
    const decode = HTMLImageElement.prototype.decode;
    HTMLImageElement.prototype.decode = async function() {
        if (pause !== 'decode' || !this.closest('.figure-preview')) return decode.call(this);
        pause = null;
        await decode.call(this);
        await new Promise(resolve => { pending.decode = resolve; });
    };
    window.race = {
        saved, pending, hold(stage) { pause = stage; },
        open() {
            const d = openFigure({cv}, labels, (blob, name) => saved.push({blob, name}));
            this.save = d.querySelector('button[type=button]');
        }
    };
    race.open();
}"""


def race_case(pw, width, touch):
    run = Run(port=free_port(), wd="/tmp/wd_figure_race")
    try:
        page = run.page(pw, flow_hidden=True, touch=touch, viewport={"width": width, "height": 940})
        page.evaluate(SETUP)
        dialog = page.locator("dialog.figure-preview[open]")
        save = dialog.locator("button[type=button]")
        image = dialog.locator("img")

        def press(control):
            control.tap() if touch else control.click()

        def ready():
            image.wait_for()
            assert save.is_enabled()

        ready()
        press(dialog.locator("summary"))
        press(dialog.locator("[name=file]"))
        ready()
        assert "private-file" in image.get_attribute("alt")
        page.evaluate("race.hold('encode')")
        press(dialog.locator("[name=sample]"))
        wait_for_js(page, "!!race.pending.encode")
        page.evaluate("race.hold('decode')")
        press(dialog.locator("[name=file]"))
        wait_for_js(page, "!!race.pending.decode")
        assert save.is_disabled()
        press(dialog.locator("[name=sample]"))
        ready()
        clean = image.get_attribute("src")
        page.evaluate("race.pending.decode(); race.pending.encode()")
        frames(page, 3)
        assert image.get_attribute("src") == clean
        assert "private-" not in image.get_attribute("alt")
        press(save)
        assert page.evaluate("""async () => {
            const [file] = race.saved;
            return race.saved.length === 1 && file.name === 'figure.png' &&
                !(await file.blob.text()).includes('private-') &&
                (await createImageBitmap(file.blob)).height === 123;
        }""")

        page.evaluate("race.open()")
        ready()
        press(dialog.locator("summary"))
        press(dialog.locator("[name=file]"))
        ready()
        note = dialog.locator("textarea")
        note.fill("private-note")
        ready()
        assert "private-note" in image.get_attribute("alt")
        assert note.evaluate("""node => {
            node.value = '';
            node.dispatchEvent(new Event('input', {bubbles:true}));
            const img = node.closest('dialog').querySelector('img');
            return img.hidden && !img.alt && !img.hasAttribute('src') && race.save.disabled;
        }"""), "Removing a note must discard its previous PNG before the debounce"
        ready()
        page.evaluate("race.old = race.save")
        page.keyboard.press("Escape")
        dialog.wait_for(state="hidden")
        page.evaluate("race.open()")
        ready()
        page.evaluate("race.old.click()")
        assert page.evaluate("race.saved.length") == 1, "Closed preview saved an old identifier"
        press(dialog.locator("summary"))
        page.evaluate("delete race.pending.decode; race.hold('decode')")
        press(dialog.locator("[name=file]"))
        wait_for_js(page, "!!race.pending.decode")
        press(dialog.locator("button[value=cancel]"))
        dialog.wait_for(state="hidden")
        page.evaluate("race.open()")
        ready()
        page.evaluate("race.pending.decode()")
        frames(page, 2)
        assert "private-" not in image.get_attribute("alt")
        press(save)
        assert page.evaluate("race.saved.length === 2 && race.saved[1].blob.text().then(s => !s.includes('private-'))")
        assert not [e for e in run.errs if e[0] in ("pageerror", "console.error")], run.errs
        print("OK preview races", width)
    finally:
        run.close()


with sync_playwright() as pw:
    race_case(pw, 1440, False)
    race_case(pw, 820, True)
