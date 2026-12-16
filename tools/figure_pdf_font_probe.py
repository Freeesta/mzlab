"""Offline coverage and searchable PDF experiment. No production imports or user input."""
import io
import json
import subprocess
from pathlib import Path

FONTS = Path(__file__).resolve().parents[1] / "mzlab/web/fonts"
COMMON = "m/z 123.4567 · MS² – MS³ −1 ±2 ×3 Δ μ é"
CHEM = "H₂O → CO₂ αβγ λ µ"
# Do not normalize: micro sign and Greek small mu are separate scientific inputs.
TARGET = COMMON + CHEM + "₀₁₂₃₄₅₆₇₈₉₊₋⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻"


def missing(cmap, text):
    return "".join(dict.fromkeys(ch for ch in text if cmap.get(ord(ch)) in (None, ".notdef")))


def check_embedding(flags, notice, metadata):
    """Conservative allowlist for these local fixtures, not a general licence parser."""
    ofl = "SIL Open Font License, Version 1.1"
    if flags not in (0, 8) or ofl not in metadata or ofl not in notice or "Copyright" not in notice:
        raise ValueError("Review embedding and subsetting rights before probing")


def sample(data, text):
    import pymupdf

    with pymupdf.open() as doc:
        page = doc.new_page()
        font = page.insert_font(fontname="Probe", fontbuffer=data)
        page.insert_text((30, 60), text, fontname="Probe", fontsize=12)
        if doc.xref_get_key(font, "ToUnicode")[0] != "xref" or not doc.extract_font(font)[3]:
            raise ValueError("Missing embedded font or ToUnicode map")
        return doc.tobytes(no_new_id=True, deflate=True)


def measure(path):
    from fontTools import subset
    from fontTools.ttLib import TTFont

    notice = path.with_name("OFL-" + path.stem.split("-")[0] + ".txt")
    with TTFont(path, recalcTimestamp=False) as font:
        flags = font["OS/2"].fsType
        check_embedding(flags, notice.read_text(encoding="utf-8"), font["name"].getDebugName(13) or "")
        cmap = font.getBestCmap()
        gaps = missing(cmap, TARGET)
        if missing(cmap, COMMON):
            raise ValueError("Missing a required fixture glyph")
        text = COMMON if missing(cmap, CHEM) else COMMON + " " + CHEM
        font.flavor = None
        raw = io.BytesIO()
        font.save(raw)
        selection = subset.Subsetter()
        selection.populate(text=text)
        selection.subset(font)
        buf = io.BytesIO()
        font.save(buf)
    blob = sample(buf.getvalue(), text)
    extracted = subprocess.check_output(
        ["pdftotext", "-enc", "UTF-8", "-raw", "-", "-"], input=blob, timeout=10
    ).decode("utf-8").rstrip("\n\r\f")
    if extracted != text:
        raise ValueError(f"Unicode round trip failed for {path.name}: {extracted!r}")
    return {
        "font": path.name, "notice": notice.name, "fsType": flags,
        "missing": gaps, "extracted": extracted, "woff2": path.stat().st_size,
        "sfnt": raw.tell(), "subset": buf.tell(), "pdf": len(blob),
    }


if __name__ == "__main__":
    print(json.dumps([measure(p) for p in sorted(FONTS.glob("*.woff2"))], ensure_ascii=False, indent=2))
