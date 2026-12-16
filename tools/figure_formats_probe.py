"""Offline developer probe for vector plots and a bounded TIFF from the PNG preview."""
import base64
import io
import json
import os
import resource
from pathlib import Path
import struct
import zlib
import subprocess
from xml.etree import ElementTree as ET

from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas

WEB = Path(__file__).resolve().parents[1] / "mzlab" / "web"
W, H, DPI = 720, 360, 300
FONT = Path("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
BLUE = "#0072b2"
AXES = [(40, 50), (40, 290), (685, 290)]
SCENES = {
    "m/z 184.0733": [(40, 290), (183, 290), (183, 85), (183, 290), (470, 290), (470, 315), (470, 290), (660, 290)],
    "RT 3.125 min": [(40, 290), (130, 308), (240, 290), (315, 70), (380, 290), (660, 290)],
}


def svg(label, points):
    # Closed set of primitives. The sole variable text is never markup or a URL.
    root = ET.Element("svg", xmlns="http://www.w3.org/2000/svg", width=str(W), height=str(H))
    for path, color in [(AXES, "black"), (points, BLUE)]:
        ET.SubElement(root, "polyline", points=" ".join(f"{x},{y}" for x, y in path),
                      fill="none", stroke=color, **{"stroke-width": "2", "stroke-linejoin": "round"})
    ET.SubElement(root, "text", x="40", y="30", **{"font-family": "DejaVu Sans", "font-size": "18"}).text = label
    return ET.tostring(root, encoding="utf-8")


def pdf(label, points):
    buf = io.BytesIO()
    doc = Canvas(buf, pagesize=(W, H), invariant=True, initialFontName="Fixture", pageCompression=0)
    doc.setFont("Fixture", 18)
    doc.drawString(40, H - 30, label)
    doc.setLineWidth(2)
    doc.setLineJoin(1)
    for path, color in [(AXES, "#000000"), (points, BLUE)]:
        doc.setStrokeColor(color)
        line = doc.beginPath()
        line.moveTo(path[0][0], H - path[0][1])
        for x, y in path[1:]:
            line.lineTo(x, H - y)
        doc.drawPath(line)
    doc.save()
    return buf.getvalue()


def pixel_bytes(width, height):
    if min(width, height) < 1 or width * height > 16777216:
        raise ValueError("outside the preview pixel budget")
    return width * height * 4


def tiff(image, deflate=False):
    # Classic little-endian TIFF, bounded strips of straight RGBA. No production encoder.
    width, height = image.size
    size = pixel_bytes(width, height)
    if image.mode != "RGBA":
        raise ValueError("expected RGBA")
    count = 14
    bits = 8 + 2 + count * 12 + 4
    resolution = bits + 8
    # Limit a strip to 256 KiB and bound the offset directory for tall images.
    stride = width * 4
    rows = min(64, 262144 // stride)
    if not rows or height > rows * 4096:
        raise ValueError("outside the strip budget")
    strips = (height + rows - 1) // rows
    offsets = resolution + 8
    counts = offsets + 4 * strips
    pixels = offsets if strips == 1 else counts + 4 * strips
    tags = [(256, 4, 1, width), (257, 4, 1, height), (258, 3, 4, bits), (259, 3, 1, 8 if deflate else 1),
            (262, 3, 1, 2), (273, 4, strips, pixels if strips == 1 else offsets), (277, 3, 1, 4), (278, 4, 1, rows),
            (279, 4, strips, size if strips == 1 else counts), (282, 5, 1, resolution), (283, 5, 1, resolution),
            (284, 3, 1, 1), (296, 3, 1, 2), (338, 3, 1, 2)]
    assert len(tags) == count
    header = struct.pack("<2sHIH", b"II", 42, 8, count)
    header += b"".join(struct.pack("<HHII", *t) for t in tags)
    header += struct.pack("<I4HII", 0, 8, 8, 8, 8, DPI, 1)
    out = io.BytesIO()
    out.write(header)
    out.seek(pixels)
    for i, y in enumerate(range(0, height, rows)):
        block = image.crop((0, y, width, min(y + rows, height))).tobytes()
        if deflate:
            block = zlib.compress(block)
        start = out.tell()
        out.write(block)
        end = out.tell()
        if strips > 1:
            out.seek(offsets + 4 * i)
            out.write(struct.pack("<I", start))
            out.seek(counts + 4 * i)
        else:
            # One LONG fits in the directory entry itself (StripByteCounts).
            out.seek(10 + 12 * next(j for j, t in enumerate(tags) if t[0] == 279) + 8)
        out.write(struct.pack("<I", len(block)))
        out.seek(end)
    assert deflate or out.tell() == pixels + size
    return out.getvalue()


def preview(page, label, points):
    data = page.evaluate("""async ([width,height,axes,trace,label,blue]) => {
        const {snapshotPanel,renderFigure}=await import('/figure-preview.js');
        const cv=document.createElement('canvas');
        cv.width=width; cv.height=height;
        const g=cv.getContext('2d');
        g.lineWidth=2; g.lineJoin='round';
        for(const [path,ink] of [[axes,'black'],[trace,blue]]) {
            g.strokeStyle=ink; g.beginPath();
            for(const [x,y] of path) g.lineTo(x,y);
            g.stroke();
        }
        g.fillStyle='black'; g.font='18px "DejaVu Sans"'; g.fillText(label,40,30);
        const snap=snapshotPanel({cv});
        try {
            const out=await renderFigure(snap,{transparent:true});
            const reader=new FileReader();
            return await new Promise((resolve,reject)=>{
                reader.onload=()=>resolve(reader.result); reader.onerror=reject;
                reader.readAsDataURL(out.blob);
            });
        } finally { snap.release(); }
    }""", [W, H, AXES, points, label, BLUE])
    return Image.open(io.BytesIO(base64.b64decode(data.split(",")[1]))).convert("RGBA")


def bounds(image):
    white = Image.new("RGB", image.size, "white")
    white.paste(image, mask=image.getchannel("A"))
    r, _, b = white.split()
    return ImageChops.subtract(b, r).point(lambda v: 255 if v > 50 else 0).getbbox()


def check(page, label, points):
    png = preview(page, label, points)
    assert png.size == (W, H)
    assert png.getchannel("A").getextrema() == (0, 255)
    trace = bounds(png)
    assert trace and trace[3] > 290
    vector = svg(label, points)
    assert vector == svg(label, points)
    root = ET.fromstring(vector)
    assert len(root.findall("{*}polyline")) == 2 and root.find("{*}text").text == label
    page.set_content(vector.decode())
    raster = Image.open(io.BytesIO(page.locator("svg").screenshot(omit_background=True))).convert("RGBA")
    assert raster.size == png.size
    doc = pdf(label, points)
    assert doc == pdf(label, points) and b"/Subtype /Image" not in doc
    assert b"/FontFile2" in doc and b"/MediaBox [ 0 0 720 360 ]" in doc
    assert subprocess.check_output(["pdftotext", "-", "-"], input=doc).decode().strip() == label
    ppm = subprocess.check_output(["pdftoppm", "-singlefile", "-r", "72", "-"], input=doc)
    printed = Image.open(io.BytesIO(ppm)).convert("RGBA")
    assert printed.size == png.size
    for other in (raster, printed):
        measured = bounds(other)
        assert measured and max(abs(a - b) for a, b in zip(trace, measured)) <= 1, (trace, measured)
    sizes = {}
    for deflate in (False, True):
        raw = tiff(png, deflate)
        assert raw == tiff(png, deflate)
        with Image.open(io.BytesIO(raw)) as decoded:
            assert decoded.size == png.size and decoded.mode == "RGBA"
            assert decoded.info["dpi"] == (DPI, DPI) and decoded.tag_v2[259] == (8 if deflate else 1)
            assert decoded.tobytes() == png.tobytes()
        sizes["deflate" if deflate else "tiff"] = len(raw)
    return dict(label=label, bounds=trace, svg=len(vector), pdf=len(doc), **sizes)


def main():
    if not __debug__:
        raise SystemExit("Run without -O to keep validation enabled")
    for dimensions in [(0, 1), (4096, 4097)]:
        try:
            pixel_bytes(*dimensions)
        except ValueError:
            continue
        raise AssertionError(dimensions)
    # Include partial alpha and a nonzero RGB triplet under a transparent pixel.
    for height in (1, 64, 65):
        sample = Image.new("RGBA", (3, height), (11, 99, 207, 123))
        sample.putpixel((0, height - 1), (255, 25, 137, 0))
        for deflate in (False, True):
            with Image.open(io.BytesIO(tiff(sample, deflate))) as decoded:
                assert decoded.tobytes() == sample.tobytes()
    attack = '</text><image href="https://invalid/"/><script>alert(1)</script>&'
    root = ET.fromstring(svg(attack, AXES))
    assert len(root) == 3 and root[-1].text == attack
    pdfmetrics.registerFont(TTFont("Fixture", str(FONT)))
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.environ.get("MZLAB_CHROMIUM"))
        page = browser.new_page(service_workers="block")
        page.route("**/*", lambda route: route.abort())
        page.route("http://localhost/", lambda route: route.fulfill(content_type="text/html", body="<html></html>"))
        for name in ("figure-preview.js", "figure-scene.js", "png-meta.js"):
            page.route("http://localhost/" + name, lambda route:
                       route.fulfill(path=WEB / route.request.url.split("/")[-1], content_type="text/javascript"))
        page.goto("http://localhost/", timeout=10000)
        for label, points in SCENES.items():
            print(json.dumps(check(page, label, points)))
        browser.close()
    print(json.dumps({"python_peak_rss": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss}))


if __name__ == "__main__":
    main()
