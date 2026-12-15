"""Licence audit of the free spectral-library sources (issue #5283, LIB-FREE-AUDIT): counts the licence of every record, never keeps data.

    python tools/library_audit.py --massbank            # the pinned MassBank release: EI and ESI records per licence
    python tools/library_audit.py --msdial              # Zenodo 10951913: the GC-EI and LC kit files
    python tools/library_audit.py --mona                # the MoNA downloads of tools/librerie_catalogo.json
    python tools/library_audit.py FILE...               # local MSP/MGF/MassBank files or zips (tests, hand checks)

Each file is streamed and read record by record (MSP, MGF or MassBank text, inside a zip too). The report lists, per file, the records per licence class and
per kind (EI = no precursor and EI or a retention index, ESI = has a precursor), the keys the records carry and the licence texts it could not classify.
The report goes to stdout and to `$GITHUB_STEP_SUMMARY`. A download that fails is a warning, not an error: the report says which part is missing.
The classes are the ones a package may hold (CC0, CC BY, CC BY-SA, dl-de/by-2-0); NC and "none" are the ones every builder drops.
"""
from __future__ import annotations

import argparse
import io
import json
import os
import re
import sys
import tempfile
import zipfile
from collections import Counter
from pathlib import Path

import librerie_extra as extra
import librerie_pacchetti as pack

MSDIAL_RECORD = "10951913"
MSDIAL_API = f"https://zenodo.org/api/records/{MSDIAL_RECORD}"
MSDIAL_WANT = re.compile(r"^(GCMS DB-Public|MSMS_Public_EXP_|MSMS_Public_ExpBioInsilico)", re.I)
MONA_IDS = ("mona-gcms", "mona-lcms-orbitrap", "mona-lcms-neg", "lipidblast-2022")
SPECTRA_EXT = (".msp", ".mgf", ".txt", ".json")       # a README or a licence file inside a zip is not a spectrum
FREE = ("CC0", "CC BY", "CC BY-SA", "dl-de/by-2-0")
LICENCE_KEY = re.compile(r"(?:^|[ \t\"';,])licen[cs]e[ \t]*[=:][ \t]*\"?([^\"';,\n]+)", re.I)
KEY = re.compile(r"^([A-Za-z$_][\w$ /-]{0,40}?)\s*[:=]", re.M)


def classify(text: str | None) -> str:
    """The licence class of a record's licence text: one of FREE, `NC`, `other: <text>` or `none`."""
    if not text or not text.strip():
        return "none"
    t = re.sub(r"[^a-z0-9/]+", " ", text.lower()).strip()
    c = t.replace(" ", "")
    if re.search(r"\bnc\b|\bby ?nc|non ?commercial", t):
        return "NC"
    if "dlde" in c.replace("/", "").replace("-", "") or "datalicencegermany" in c:
        return "dl-de/by-2-0"
    if re.search(r"\bnd\b|no ?deriv", t):
        return "other: " + text.strip()[:40]
    if "cc0" in c or "publicdomain" in c or "zero" in c:
        return "CC0"
    if "bysa" in c or "sharealike" in c:
        return "CC BY-SA"
    if "ccby" in c or "creativecommonsattribution" in c or re.fullmatch(r"by\d?(\.\d)?", c):
        return "CC BY"
    return "other: " + text.strip()[:40]


def split_records(text: str):
    """Records of an MSP (blank-line separated), MGF (BEGIN/END IONS) or MassBank text (`//` ends one) file, as text blocks."""
    if re.search(r"^[ \t]*BEGIN IONS", text, re.M | re.I):
        for m in re.finditer(r"BEGIN IONS(.*?)END IONS", text, re.S | re.I):
            yield m.group(1)
    elif re.search(r"^ACCESSION:", text, re.M):
        for part in text.split("\n//"):
            if part.strip():
                yield part
    else:
        for part in re.split(r"\n\s*\n", text):
            if part.strip():
                yield part


def describe(rec: str) -> tuple[str, str]:
    """(kind, licence class) of one record: EI or ESI-like, and its licence."""
    lic = None
    m = re.search(r"^[ \t]*(?:LICENSE|LICENCE)[ \t]*[:=][ \t]*(.+)$", rec, re.M | re.I) or LICENCE_KEY.search(rec)
    if m:
        lic = m.group(1)
    prec = re.search(r"^[ \t]*(?:PRECURSORMZ|PRECURSOR_MZ|PEPMASS|PRECURSOR_M/Z|MS\$FOCUSED_ION:[ \t]*PRECURSOR_M/Z)[ \t]*[:=]?[ \t]*([0-9]+(?:\.[0-9]+)?)", rec, re.M | re.I)
    has_prec = bool(prec) and float(prec.group(1)) > 0
    ei = bool(re.search(r"(IONIZATION|IONIZATION_TYPE|IONISATION)\s*[:=]?\s*(EI|electron)", rec, re.I)) or bool(re.search(r"(KOVATS|RETENTIONINDEX|RETENTION_INDEX|^RI\s*[:=])", rec, re.I | re.M))
    return ("ESI/other with precursor" if has_prec else "EI/no precursor" if ei else "no precursor, not EI"), classify(lic)


def audit_text(text: str, tally: dict) -> None:
    for i, rec in enumerate(split_records(text)):
        kind, lic = describe(rec)
        tally["records"][(kind, lic)] += 1
        if i < 200:
            tally["keys"].update(k.strip() for k in KEY.findall(rec))
        if lic.startswith("other: "):
            tally["unknown"][lic[7:]] += 1


def audit_blob(name: str, data: bytes, tally: dict) -> None:
    if data[:2] == b"PK":
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            for info in z.infolist():
                if not info.is_dir() and info.filename.lower().endswith(SPECTRA_EXT):
                    audit_text(z.read(info).decode("utf-8", "replace"), tally)
    else:
        audit_text(data.decode("utf-8", "replace"), tally)


def audit_massbank_zip(zpath: Path, tally: dict) -> None:
    """The MassBank release: one text file per record, so the contributor folder is counted too."""
    with zipfile.ZipFile(zpath) as z:
        for info in z.infolist():
            base = info.filename.rsplit("/", 1)[-1]
            if info.is_dir() or not (base.startswith("MSBNK-") and base.endswith(".txt")):
                continue
            rec = z.read(info).decode("utf-8", "replace")
            kind, lic = describe(rec)
            tally["records"][(kind, lic)] += 1
            parts = info.filename.split("/")
            tally["contributors"][(parts[-2] if len(parts) >= 3 else "?", kind, lic)] += 1
            if sum(tally["records"].values()) <= 200:
                tally["keys"].update(k.strip() for k in KEY.findall(rec))
            if lic.startswith("other: "):
                tally["unknown"][lic[7:]] += 1


def new_tally() -> dict:
    return {"records": Counter(), "keys": Counter(), "unknown": Counter(), "contributors": Counter()}


def render(name: str, tally: dict) -> str:
    out = [f"### {name}", "", "| Kind | Licence class | Records |", "|---|---|---|"]
    for (kind, lic), n in sorted(tally["records"].items(), key=lambda kv: (kv[0][0], -kv[1])):
        out.append(f"| {kind} | {lic} | {n} |")
    free = sum(n for (k, lic), n in tally["records"].items() if lic in FREE)
    total = sum(tally["records"].values())
    out += ["", f"Records with a free licence class: {free} of {total}. This is a candidate count only: the builders still apply their own rules (MS2, ESI, polarity, peaks) and the exact licence version is read from the records.", ""]
    if tally["unknown"]:
        out += ["Licence texts not classified (top 10): " + "; ".join(f"`{t}` ×{n}" for t, n in tally["unknown"].most_common(10)), ""]
    if tally["keys"]:
        out += ["Keys seen in the first records: " + ", ".join(f"`{k}`" for k, _ in tally["keys"].most_common(30)), ""]
    if tally["contributors"]:
        top = Counter()
        for (c, kind, lic), n in tally["contributors"].items():
            if kind != "ESI/other with precursor":
                top[(c, kind, lic)] += n
        out += ["EI-like records per contributor (top 15):", "", "| Contributor | Kind | Licence | Records |", "|---|---|---|---|"]
        out += [f"| {c} | {k} | {lic} | {n} |" for (c, k, lic), n in top.most_common(15)]
        out.append("")
    return "\n".join(out)


def msdial_files() -> list[tuple[str, str, str | None]]:
    import urllib.request
    req = urllib.request.Request(MSDIAL_API, headers={"User-Agent": "mzlab-ci", "Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        rec = json.load(r)
    out = []
    for f in rec.get("files", []):
        name = f.get("key") or f.get("filename") or ""
        if MSDIAL_WANT.search(name):
            ck = str(f.get("checksum", ""))
            url = (f.get("links") or {}).get("self") or f"{MSDIAL_API}/files/{name}/content"
            out.append((name, url, ck[4:] if ck.startswith("md5:") else None))
    return sorted(out)


def run_downloads(todo: list[tuple[str, str, str | None]], reports: list[str]) -> None:
    with tempfile.TemporaryDirectory(prefix="mzlab-audit-") as tmp:
        for name, url, md5 in todo:
            dest = Path(tmp) / "download"
            try:
                extra.fetch(url, dest, md5)
                t = new_tally()
                audit_blob(name, dest.read_bytes(), t)
            except (ConnectionError, OSError, zipfile.BadZipFile, SystemExit) as e:    # SystemExit: a checksum that does not match
                print(f"::warning::{name}: not read ({e})")
                reports.append(f"### {name}\n\nNot read: {e}.\n")
                dest.unlink(missing_ok=True)
                continue
            reports.append(render(name, t))
            dest.unlink()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("files", nargs="*", type=Path)
    ap.add_argument("--massbank", action="store_true")
    ap.add_argument("--msdial", action="store_true")
    ap.add_argument("--mona", action="store_true")
    a = ap.parse_args()
    reports: list[str] = []
    for f in a.files:
        t = new_tally()
        audit_blob(f.name, f.read_bytes(), t)
        reports.append(render(f.name, t))
    if a.massbank:
        with tempfile.TemporaryDirectory(prefix="mzlab-audit-") as tmp:
            z = Path(tmp) / "massbank.zip"
            try:
                pack.download(pack.ZIP_URL, z, pack.ZIP_SHA256)
                t = new_tally()
                audit_massbank_zip(z, t)
                reports.append(render(f"MassBank {pack.VERSION}", t))
            except (ConnectionError, OSError, zipfile.BadZipFile, SystemExit) as e:
                print(f"::warning::MassBank: download failed ({e})")
                reports.append(f"### MassBank\n\nNot read: the download failed ({e}).\n")
    if a.msdial:
        try:
            files = msdial_files()
        except OSError as e:
            print(f"::warning::MS-DIAL: the file list failed ({e})")
            files = None
            reports.append(f"### MS-DIAL kit\n\nNot read: the file list failed ({e}).\n")
        if files is not None:
            if not files:
                reports.append("### MS-DIAL kit\n\nNot read: the Zenodo record lists no file that matches the audit's name patterns.\n")
            run_downloads(files, reports)
    if a.mona:
        by = {s["id"]: s for s in pack.load_sources()}
        todo = []
        for i in MONA_IDS:
            if i in by and by[i].get("download"):
                todo.append((i, by[i]["download"], None))
            else:
                reports.append(f"### {i}\n\nNot read: no download URL in tools/librerie_catalogo.json.\n")
        run_downloads(todo, reports)
    if not (a.files or a.massbank or a.msdial or a.mona):
        ap.error("name at least one source (--massbank, --msdial, --mona) or a file")
    text = "# Licence audit of the free spectral-library sources\n\n" + "\n".join(reports)
    print(text)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as fh:
            fh.write(text + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
