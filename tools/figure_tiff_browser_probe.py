"""Offline Linux probe of the Rust TIFF writer on the same PNG preview in Chromium and the CLI."""
import argparse
import base64
import io
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from PIL import Image
from playwright.sync_api import sync_playwright

from figure_formats_probe import DPI, H, SCENES, W, WEB, bounds, preview

ROOT = WEB.parents[1]
ORIGIN = "http://localhost/"
MODULE = "mzlab_rotte_wasm"

# Measure linear memory before serialising any output to the test driver.
ENCODE = """async ([raw, width, height, dpi]) => {
    const pixels = Uint8Array.from(atob(raw), c => c.charCodeAt(0));
    const {default: init, figure_tiff} = await import('/mzlab_rotte_wasm.js');
    if (!figure_tiff) throw Error('Rebuild the rotte web module with figure_tiff');
    const {memory} = await init();
    const before = memory.buffer.byteLength;
    for (const [h, reason] of [[4096, 'pixel_length'], [4097, 'dimensions']]) {
        let refusal, calls = 0;
        try {
            figure_tiff(new Uint8Array(0), 4096, h, dpi, () => calls++);
        } catch (e) { refusal = JSON.parse(String(e)); }
        if (calls || refusal?.error_key !== 'err.export.invalid' || refusal.params.reason !== reason)
            throw Error('Unexpected response at the pixel limit');
    }
    const parts = [];
    let offset = 0;
    const size = figure_tiff(pixels, width, height, dpi, (at, part) => {
        if (at !== offset || !(part instanceof Uint8Array) || !part.length || part.length > 65536)
            throw Error('Invalid TIFF stream');
        offset += part.length;
        parts.push(part);
    });
    if (size !== offset || parts.length < 2) throw Error('Incomplete TIFF');
    const after = memory.buffer.byteLength;
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob(parts, {type:'image/tiff'}));
    a.download = 'preview.tiff';
    a.click();
    return {before, after, chunks: parts.length};
}"""


def verify(data, image):
    with Image.open(io.BytesIO(data)) as decoded:
        assert decoded.format == "TIFF" and decoded.mode == "RGBA" and decoded.size == (W, H)
        tags = decoded.tag_v2
        assert tags[282] == tags[283] == DPI and tags[296] == 2
        assert tags[259] == 1 and tags[338] == (2,)
        rows = tags[278]
        assert 0 < rows <= 64 and H % rows
        assert tags[279] == tuple(4 * W * min(rows, H - y) for y in range(0, H, rows))
        assert decoded.tobytes() == image.tobytes()


def native(cli, image):
    with TemporaryDirectory() as tmp:
        src, dst = Path(tmp) / "in.rgba", Path(tmp) / "out.tiff"
        src.write_bytes(image.tobytes())
        result = subprocess.check_output([cli, "file", "figure", src, "--format", "tiff", "--out", dst,
                                          "--width", str(W), "--height", str(H), "--dpi", str(DPI), "--json"])
        data = dst.read_bytes()
        assert json.loads(result) == {"schema": "figure-export/1", "format": "tiff", "width": W,
                                      "height": H, "dpi": DPI, "bytes": len(data)}
        return data


def renderer_peak(browser):
    """Largest individual renderer high-water mark in this fresh Chromium instance."""
    session = browser.new_browser_cdp_session()
    try:
        processes = session.send("SystemInfo.getProcessInfo")["processInfo"]
    finally:
        session.detach()
    peaks = []
    for proc in processes:
        if proc["type"] == "renderer":
            try:
                lines = Path(f"/proc/{proc['id']}/status").read_text().splitlines()
            except FileNotFoundError:
                continue
            peaks.extend(int(line.split()[1]) for line in lines if line.startswith("VmHWM:"))
    if not peaks:
        raise RuntimeError("Renderer VmHWM unavailable. Run locally on Linux with /proc access.")
    return max(peaks)


def check(browser, args, width, height, label, points):
    page = browser.new_page(viewport={"width": width, "height": height}, has_touch=width == 820,
                            service_workers="block")
    requests = []
    allowed = {name: WEB / name for name in ("figure-preview.js", "figure-scene.js", "png-meta.js")}
    allowed[MODULE + ".js"] = args.rotte / (MODULE + ".js")
    allowed[MODULE + "_bg.wasm"] = args.rotte / (MODULE + "_bg.wasm")

    def serve(route):
        url = route.request.url
        name = url.removeprefix(ORIGIN)
        requests.append(name)
        if url == ORIGIN:
            route.fulfill(content_type="text/html", body="<html></html>")
        elif url.startswith(ORIGIN) and name in allowed:
            mime = "application/wasm" if name.endswith(".wasm") else "text/javascript"
            route.fulfill(path=allowed[name], content_type=mime)
        else:
            route.abort()

    page.route("**/*", serve)
    page.goto(ORIGIN)
    image = preview(page, label, points)
    assert image.size == (W, H) and image.getchannel("A").getextrema() == (0, 255)
    assert bounds(image)[3] > 290
    assert not any(name.startswith(MODULE) for name in requests)
    baseline = renderer_peak(browser)
    with page.expect_download() as download:
        memory = page.evaluate(ENCODE, [base64.b64encode(image.tobytes()).decode(), W, H, DPI])
    peak = renderer_peak(browser)
    assert requests.count(MODULE + "_bg.wasm") == 1 and set(requests) <= set(allowed) | {""}
    data = download.value.path().read_bytes()
    verify(data, image)
    assert data == native(args.cli, image)
    return dict(label=label, viewport=[width, height], tiff_bytes=len(data), wasm_memory_bytes=memory,
                renderer_hwm_kib=[baseline, peak], module_bytes=allowed[MODULE + "_bg.wasm"].stat().st_size)


def main():
    if not __debug__:
        raise SystemExit("Run without -O to keep validation enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rotte", type=Path, default=ROOT / "site/static/wasm-feat/rotte")
    parser.add_argument("--cli", type=Path, default=ROOT / "target/release/mzlab-cli")
    args = parser.parse_args()
    args.cli = args.cli.resolve()
    for path in (args.cli, args.rotte / (MODULE + ".js"), args.rotte / (MODULE + "_bg.wasm")):
        if not path.is_file():
            parser.error(f"Missing build input: {path}")
    with sync_playwright() as pw:
        for width, height in [(1440, 900), (820, 1180)]:
            for label, points in SCENES.items():
                browser = pw.chromium.launch(executable_path=os.environ.get("MZLAB_CHROMIUM"))
                try:
                    print(json.dumps(check(browser, args, width, height, label, points)))
                finally:
                    browser.close()


if __name__ == "__main__":
    main()
