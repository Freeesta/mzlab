"""Draw the background of the Mac installer window (crates/mzlab-desktop/dmg-background.png, 660x400).

The icons of mzLab and of Applications sit on top of it at the positions set in tauri.conf.json (bundle.macOS.dmg), so
the arrow and the text here must line up with them. Only needs Pillow. From the project root:  python3 tools/make_dmg_background.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[1] / "crates" / "mzlab-desktop" / "dmg-background.png"
W, H, S = 660, 400, 4  # drawn 4x larger, then shrunk, for smooth edges
BG, INK, MUTED, LINE = (247, 248, 250), (37, 40, 44), (94, 102, 118), (59, 67, 80)


def font(size: int) -> ImageFont.FreeTypeFont:
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/System/Library/Fonts/Helvetica.ttc"):
        if Path(p).exists():
            return ImageFont.truetype(p, size * S)
    return ImageFont.load_default()


def main() -> None:
    im = Image.new("RGB", (W * S, H * S), BG)
    d = ImageDraw.Draw(im)
    d.text((W * S // 2, 62 * S), "Drag mzLab to Applications", font=font(24), fill=INK, anchor="mm")
    d.text((W * S // 2, 96 * S), "to install it", font=font(15), fill=MUTED, anchor="mm")
    y = 170 * S  # same height as the icon centres
    d.line([(280 * S, y), (370 * S, y)], fill=LINE, width=5 * S)
    d.polygon([(362 * S, y - 14 * S), (386 * S, y), (362 * S, y + 14 * S)], fill=LINE)
    im.resize((W, H), Image.LANCZOS).save(OUT, optimize=True)


if __name__ == "__main__":
    main()
