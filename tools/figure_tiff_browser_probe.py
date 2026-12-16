"""Offline Linux probe of the Rust TIFF writer on the same PNG preview in Chromium and the CLI."""
import argparse
import base64
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / "mzlab" / "web"
MAX_EDGE = 4096
ORIGIN = "http://localhost/"
MODULE = "mzlab_rotte_wasm"

# Measure linear memory before serialising any output to the test driver.
ENCODE = """async ([raw, width, height, dpi]) => {
    const pixels = raw === null ? new Uint8Array(width * height * 4) : Uint8Array.from(atob(raw), c => c.charCodeAt(0));
    if (raw === null) {
        for (let y = 0, i = 0; y < height; y++) for (let x = 0; x < width; x++) {
            pixels[i++] = x;
            pixels[i++] = y;
            pixels[i++] = ((y >> 8) << 4) | (x >> 8);
            pixels[i++] = x + y;
        }
    }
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
    from PIL import Image
    from figure_formats_probe import DPI, H, W

    with Image.open(io.BytesIO(data)) as decoded:
        assert decoded.format == "TIFF" and decoded.mode == "RGBA" and decoded.size == (W, H)
        tags = decoded.tag_v2
        assert tags[282] == tags[283] == DPI and tags[296] == 2
        assert tags[259] == 1 and tags[338] == (2,)
        rows = tags[278]
        assert 0 < rows <= 64 and H % rows
        assert tags[279] == tuple(4 * W * min(rows, H - y) for y in range(0, H, rows))
        assert decoded.tobytes() == image.tobytes()


def cli_export(cli, src, dst, width, height, dpi):
    result = subprocess.check_output([cli, "file", "figure", src, "--format", "tiff", "--out", dst,
                                      "--width", str(width), "--height", str(height), "--dpi", str(dpi), "--json"])
    assert json.loads(result) == {"schema": "figure-export/1", "format": "tiff", "width": width,
                                  "height": height, "dpi": dpi, "bytes": dst.stat().st_size}


def native(cli, image):
    from figure_formats_probe import DPI, H, W

    with TemporaryDirectory() as tmp:
        src, dst = Path(tmp) / "in.rgba", Path(tmp) / "out.tiff"
        src.write_bytes(image.tobytes())
        cli_export(cli, src, dst, W, H, DPI)
        return dst.read_bytes()


def rgba_row(y):
    """The low coordinate bytes, both high nibbles and straight alpha."""
    row = bytearray(MAX_EDGE * 4)
    ramp = bytes(range(256))
    row[0::4] = ramp * 16
    row[1::4] = bytes([y % 256]) * MAX_EDGE
    row[2::4] = b"".join(bytes([(y // 256) * 16 + block]) * 256 for block in range(16))
    row[3::4] = (ramp * 17)[y % 256:y % 256 + MAX_EDGE]
    return row


def digest(path):
    sha = hashlib.sha256()
    with path.open("rb") as stream:
        for part in iter(lambda: stream.read(65536), b""):
            sha.update(part)
    return sha.hexdigest()


def native_max(cli, dpi):
    # Delete both large files before launching Chromium.
    with TemporaryDirectory() as tmp:
        src, dst = Path(tmp) / "in.rgba", Path(tmp) / "out.tiff"
        with src.open("wb") as stream:
            for y in range(MAX_EDGE):
                stream.write(rgba_row(y))
        cli_export(cli, src, dst, MAX_EDGE, MAX_EDGE, dpi)
        return digest(dst)


def verify_max(path, dpi, expected):
    from PIL import Image

    assert digest(path) == expected
    with Image.open(path) as image:
        assert image.format == "TIFF" and image.mode == "RGBA" and image.size == (MAX_EDGE, MAX_EDGE)
        tags = image.tag_v2
        assert tags[282] == tags[283] == dpi and tags[296] == 2
        assert tags[259] == 1 and tags[338] == (2,)
        assert tags[278] == 16 and tags[279] == (262144,) * 256
        for y in range(MAX_EDGE):
            assert image.crop((0, y, MAX_EDGE, y + 1)).tobytes() == rgba_row(y), y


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


def check(browser, args, width, height, label, points, expected=None):
    from figure_formats_probe import DPI, H, W, bounds, preview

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
    if expected is None:
        image = preview(page, label, points)
        assert image.size == (W, H) and image.getchannel("A").getextrema() == (0, 255)
        assert bounds(image)[3] > 290
        params = [base64.b64encode(image.tobytes()).decode(), W, H, DPI]
    else:
        params = [None, MAX_EDGE, MAX_EDGE, DPI]
    assert not any(name.startswith(MODULE) for name in requests)
    baseline = renderer_peak(browser)
    with page.expect_download() as download:
        memory = page.evaluate(ENCODE, params)
    path = download.value.path()
    peak = renderer_peak(browser)
    assert requests.count(MODULE + "_bg.wasm") == 1 and set(requests) <= set(allowed) | {""}
    report = dict(label=label, viewport=[width, height], tiff_bytes=path.stat().st_size, wasm_memory_bytes=memory,
                  renderer_hwm_kib=[baseline, peak], module_bytes=allowed[MODULE + "_bg.wasm"].stat().st_size)
    if expected is None:
        data = path.read_bytes()
        verify(data, image)
        assert data == native(args.cli, image)
    else:
        verify_max(path, DPI, expected)
        report.update(width=MAX_EDGE, height=MAX_EDGE, dpi=DPI, sha256=expected,
                      cli_sha256=digest(args.cli), wasm_sha256=digest(allowed[MODULE + "_bg.wasm"]))
    return report


def main():
    if not __debug__:
        raise SystemExit("Run without -O to keep validation enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rotte", type=Path, default=ROOT / "site/static/wasm-feat/rotte")
    parser.add_argument("--cli", type=Path, default=ROOT / "target/release/mzlab-cli")
    parser.add_argument("--max-size", action="store_true", help="run only the 4096 x 4096 RGBA8 stress case")
    args = parser.parse_args()
    args.cli = args.cli.resolve()
    for path in (args.cli, args.rotte / (MODULE + ".js"), args.rotte / (MODULE + "_bg.wasm")):
        if not path.is_file():
            parser.error(f"Missing build input: {path}")
    from playwright.sync_api import sync_playwright
    from figure_formats_probe import DPI, SCENES

    expected = native_max(args.cli, DPI) if args.max_size else None
    cases = [("max-size", None)] if args.max_size else SCENES.items()
    with sync_playwright() as pw:
        for width, height in [(1440, 900), (820, 1180)]:
            for label, points in cases:
                browser = pw.chromium.launch(executable_path=os.environ.get("MZLAB_CHROMIUM"))
                try:
                    print(json.dumps(check(browser, args, width, height, label, points, expected)))
                finally:
                    browser.close()


if __name__ == "__main__":
    main()
