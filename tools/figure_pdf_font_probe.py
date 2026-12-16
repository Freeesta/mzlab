"""Offline coverage and searchable PDF experiment. No production imports or user input."""
import argparse
import hashlib
import io
import json
import subprocess
from pathlib import Path

FONTS = Path(__file__).resolve().parents[1] / "mzlab/web/fonts"
COMMON = "m/z 123.4567 · MS² – MS³ −1 ±2 ×3 Δ μ é"
CHEM = "H₂O → CO₂ αβγ λ µ"
# Do not normalize: micro sign and Greek small mu are separate scientific inputs.
TARGET = " ".join((COMMON, CHEM, "₀₁₂₃₄₅₆₇₈₉₊₋⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻"))


# Only the reviewed local DejaVu Sans Book 2.37 fixture and its embedded
# Bitstream Vera and Arev terms. A different build requires a fresh review.
DEJAVU_SHA256 = "57f73e11f51999432bf7ab22ce55b6f945d5eca1bf824404cfa9ec2e3718c84e"
DEJAVU_TERMS_SHA256 = "f1d7e97481cf4ac81f2d3ab8b14a483fb34b0b4824a3f8d2b1c70a6fa86a3b08"


def check_dejavu(flags, metadata):
    if flags != 0 or hashlib.sha256(metadata.encode("utf-8")).hexdigest() != DEJAVU_TERMS_SHA256:
        raise ValueError("Review this DejaVu build and its Bitstream Vera and Arev terms")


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


def build(path, *, dejavu=False):
    data = path.read_bytes()
    if dejavu and hashlib.sha256(data).hexdigest() != DEJAVU_SHA256:
        raise ValueError("Unexpected local DejaVu font. Review a new version before opening it.")
    from fontTools import subset
    from fontTools.ttLib import TTFont

    with TTFont(io.BytesIO(data), recalcTimestamp=False) as font:
        flags = font["OS/2"].fsType
        terms = font["name"].getDebugName(13) or ""
        cmap = font.getBestCmap()
        gaps = missing(cmap, TARGET)
        if dejavu:
            check_dejavu(flags, terms)
            if gaps:
                raise ValueError("Missing scientific fallback glyphs")
            text = TARGET
            notice_name = "name ID 13"
            source = {"ttf": len(data), "font_sha256": DEJAVU_SHA256,
                      "terms_sha256": DEJAVU_TERMS_SHA256}
        else:
            notice = path.with_name("OFL-" + path.stem.split("-")[0] + ".txt")
            check_embedding(flags, notice.read_text(encoding="utf-8"), terms)
            if missing(cmap, COMMON):
                raise ValueError("Missing a required fixture glyph")
            text = COMMON if missing(cmap, CHEM) else COMMON + " " + CHEM
            notice_name = notice.name
            source = {"woff2": len(data)}
        font.flavor = None
        raw = io.BytesIO()
        font.save(raw)
        options = subset.Options()
        if dejavu:
            options.drop_tables.append("FFTM")  # FontForge timestamps
        selection = subset.Subsetter(options=options)
        selection.populate(text=text)
        selection.subset(font)
        buf = io.BytesIO()
        font.save(buf)
    row = {"font": path.name, "notice": notice_name, "fsType": flags, "missing": gaps,
           **source, "sfnt": raw.tell()}
    return row, text, buf.getvalue(), sample(buf.getvalue(), text)


def check_bounds(box, width, height):
    x0, y0, x1, y1 = box
    if not (0 <= x0 < x1 <= width and 0 <= y0 < y1 <= height):
        raise ValueError("Text bounds outside the page or empty")


def inspect_text(blob, text):
    import pymupdf

    with pymupdf.open(stream=blob, filetype="pdf") as doc:
        page = doc[0]
        marks = page.get_bboxlog()
        if len(doc) != 1 or len(marks) != 1 or marks[0][0] != "fill-text":
            raise ValueError("Expected one painted line on a single page")
        chars = [c for span in page.get_texttrace() for c in span["chars"]]
        if len(chars) != len(text) or any(c[1] <= 0 for c in chars):
            raise ValueError("Incomplete glyph coverage in embedded subset")
        box = marks[0][1]
        check_bounds(box, page.rect.width, page.rect.height)
        return {"page_pt": [page.rect.width, page.rect.height], "ink_pt": box}


def measure(path, **options):
    # Reopen the original font for each pass. Reusing a subset would mask drift.
    row, text, subset, blob = build(path, **options)
    _, _, second_subset, second_pdf = build(path, **options)
    if subset != second_subset or blob != second_pdf:
        raise ValueError(f"Non-deterministic subset or PDF for {path.name}")
    extracted = subprocess.check_output(
        ["pdftotext", "-enc", "UTF-8", "-raw", "-", "-"], input=blob, timeout=10
    ).decode("utf-8").rstrip("\n\r\f")
    if extracted != text:
        raise ValueError(f"Unicode round trip failed for {path.name}: {extracted!r}")
    return {
        **row, **inspect_text(blob, text), "extracted": extracted,
        "subset": len(subset), "pdf": len(blob),
        "subset_sha256": hashlib.sha256(subset).hexdigest(),
        "pdf_sha256": hashlib.sha256(blob).hexdigest(),
    }


def verify(row):
    """Check live measurements against the documented coverage before reporting sizes."""
    atkinson = row["font"].startswith("Atkinson")
    expected = COMMON if atkinson else COMMON + " " + CHEM
    if not 0 < row["subset"] < row["sfnt"] or row["pdf"] <= 0:
        raise ValueError("Invalid embedded subset size")
    if row["fsType"] != (0 if atkinson else 8) or row["extracted"] != expected:
        raise ValueError("Review embedding flags and extracted labels")
    gaps = row["missing"]
    if not set("₊₋⁺⁻") <= set(gaps) or (atkinson and not set("µ₂→") <= set(gaps)) or (
        not atkinson and gaps != "₊₋⁺⁻"
    ):
        raise ValueError("Update the documented scientific glyph coverage")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dejavu", type=Path, help="probe only the pinned local DejaVu Sans TTF")
    args = parser.parse_args()
    if args.dejavu:
        rows = [measure(args.dejavu, dejavu=True)]
    else:
        rows = [measure(p) for p in sorted(FONTS.glob("*.woff2"))]
        if len(rows) != 4:
            raise ValueError("Expected four bundled fonts")
        for row in rows:
            verify(row)
    print(json.dumps(rows, ensure_ascii=False, indent=2))
