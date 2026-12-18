#!/usr/bin/env python3
"""Reads two outside sources for the libraries work of issue #5238 on a GitHub runner (the cloud container cannot reach them). Changes nothing; prints a
Markdown report and, for the contaminants, writes a CSV of the InChIKey skeletons (first block, 14 letters) for the spot check against Keller 2008 (CONT-IKEYS).

    python tools/library_sources_audit.py --msdial-kit            # LIB-CATALOG-VS19: which MS-DIAL kit version is the newest, its files, sizes, MD5
    python tools/library_sources_audit.py --contaminants OUT.csv   # CONT-IKEYS: the open LC-MS contaminant compendium (CC BY 4.0 data)
"""
from __future__ import annotations

import argparse
import csv
import json
import re
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
from pathlib import Path

ZENODO = "https://zenodo.org/api/records"
CONTAMINANTS_REPO = "https://github.com/aquachdb/lcms-contaminants"
SKEL = re.compile(r"^[A-Z]{14}$")                  # the compendium keeps the first block only


def get_json(url: str) -> dict:
    req = urllib.request.Request(url, headers={"User-Agent": "mzlab-ci", "Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def zip_listing(url: str) -> list[str]:
    """Names and sizes inside a zip (downloaded to a temporary file: the runner has room)."""
    import shutil
    import zipfile
    if not url:
        return ["    (no download link)"]
    with tempfile.TemporaryDirectory(prefix="mzlab-kit-") as tmp:
        z = Path(tmp) / "kit.zip"
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "mzlab-ci"})
            with urllib.request.urlopen(req, timeout=600) as r, z.open("wb") as f:
                shutil.copyfileobj(r, f, 1 << 20)
            with zipfile.ZipFile(z) as zf:
                rows = []
                for i in zf.infolist()[:80]:
                    rows.append(f"    - inside: `{i.filename}` {i.file_size} B")
                    if i.filename.lower().endswith(".msp"):
                        with zf.open(i) as f:                                # the first records say the kit version, the licence and the fields
                            head = f.read(6000).decode("utf-8", "replace")
                            rows.append("      head: " + repr(head[:2500]))
                            tail = [ln for ln in head.splitlines() if re.search(r"VS\d+|version|licen|MSMS-Public|source", ln, re.I)]
                            rows.append("      lines naming a version, licence or source: " + repr(tail[:12]))
                return rows
        except (OSError, zipfile.BadZipFile) as e:
            return [f"    (not listed: {e})"]


def msdial_kit() -> str:
    q = urllib.parse.urlencode({"q": '"MS-DIAL" AND (VS19 OR VS18 OR VS17)', "sort": "mostrecent", "size": 10})
    out = ["### MS-DIAL kit versions on Zenodo\n"]
    try:
        hits = get_json(f"{ZENODO}?{q}").get("hits", {}).get("hits", [])
        cur = get_json(f"{ZENODO}/10951913")
    except OSError as e:
        return f"### MS-DIAL kit\n\nNot read: {e}\n"
    out.append(f"Record 10951913 (the catalogue's source): `{cur['metadata'].get('title')}`, version `{cur['metadata'].get('version')}`, DOI {cur.get('doi')}, "
               f"concept DOI {cur.get('conceptdoi')}, licence {(cur['metadata'].get('license') or {}).get('id')}.\n")
    latest = (cur.get("links") or {}).get("latest")
    if latest:
        try:
            hits = [get_json(latest)] + hits
        except OSError as e:
            out.append(f"The latest-version link failed: {e}\n")
    seen = set()
    for h in hits:
        if h["id"] in seen:
            continue
        seen.add(h["id"])
        m = h["metadata"]
        out.append(f"- record {h['id']}: `{m.get('title')}`, description `{re.sub(r'<[^>]+>', ' ', m.get('description') or '')[:600]}`, version `{m.get('version')}`, published {m.get('publication_date')}, licence {(m.get('license') or {}).get('id')}, "
                   f"{len(h.get('files', []))} files, link {h['links'].get('self_html')}")
        for f in h.get("files", []):
            out.append(f"  - `{f.get('key')}` {f.get('size')} B {f.get('checksum')}")
            if f.get("key", "").endswith(".zip") and 1e6 < f.get("size", 0) < 3e9 and h["id"] == hits[0]["id"]:
                out.extend(zip_listing((f.get("links") or {}).get("self", "")))
    return "\n".join(out) + "\n"


def contaminants(dest: Path) -> str:
    with tempfile.TemporaryDirectory(prefix="mzlab-cont-") as tmp:
        r = subprocess.run(["git", "clone", "--depth", "1", CONTAMINANTS_REPO, tmp], capture_output=True, text=True)
        if r.returncode:
            return f"### Contaminant compendium\n\nNot read: `git clone` failed: {r.stderr.strip()[:300]}\n"
        root = Path(tmp)
        sha = subprocess.run(["git", "-C", tmp, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        out = [f"### Contaminant compendium (aquachdb/lcms-contaminants) at commit `{sha}`\n", "Files: " + ", ".join(sorted(str(p.relative_to(root)) for p in root.rglob("*") if p.is_file() and ".git" not in p.parts))[:1500] + "\n"]
        for p in sorted(root.glob("LICEN*")):
            out.append(f"{p.name}: `{p.read_text(errors='replace')[:200]!r}`\n")
        out.append("LICENSE-DATA.md: " + repr((root / "LICENSE-DATA.md").read_text(errors="replace")[:2500]) + "\n" if (root / "LICENSE-DATA.md").exists() else "")
        rows, skel = [], set()
        for p in sorted(root.rglob("*")):
            if p.suffix.lower() not in (".csv", ".tsv") or ".git" in p.parts:
                continue
            with p.open(newline="", encoding="utf-8", errors="replace") as f:
                text = f.read()
            dialect = csv.excel_tab if p.suffix.lower() == ".tsv" else csv.excel
            rd = list(csv.DictReader(text.splitlines(), dialect=dialect))
            cols = list(rd[0].keys()) if rd else []
            key_col = next((c for c in cols if "inchikey" in c.lower().replace("_", "")), None)
            import hashlib
            out.append(f"- `{p.relative_to(root)}`: SHA-256 `{hashlib.sha256(p.read_bytes()).hexdigest()}`, {len(rd)} rows, columns {cols}, key column `{key_col}`")
            if not key_col:
                continue
            extra = [c for c in ("contaminant_name", "neutral_formula", "category", "pubchem_cid", "n_ms2_spectra", "ms2_license_tier", "confidence") if c in cols]
            for row in rd:
                k = (row.get(key_col) or "").strip()
                if SKEL.match(k):
                    skel.add(k)
                    rows.append((k, *(row.get(c, "") for c in extra)))
        with dest.open("w", newline="", encoding="utf-8") as f:
            w = csv.writer(f)
            w.writerow(["skeleton", "contaminant_name", "neutral_formula", "category", "pubchem_cid", "n_ms2_spectra", "ms2_license_tier", "confidence"])
            w.writerows(sorted(set(rows)))
        out.append(f"\n{len(rows)} rows with a key skeleton, {len(skel)} distinct skeletons; written to `{dest}` for the spot check against Keller 2008.\n")
        return "\n".join(out) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--msdial-kit", action="store_true")
    ap.add_argument("--contaminants", type=Path, metavar="OUT.csv")
    a = ap.parse_args()
    if not (a.msdial_kit or a.contaminants):
        ap.error("name a source")
    parts = []
    if a.msdial_kit:
        parts.append(msdial_kit())
    if a.contaminants:
        parts.append(contaminants(a.contaminants))
    print("# Sources of the libraries work (#5238)\n\n" + "\n".join(parts))
    return 0


if __name__ == "__main__":
    sys.exit(main())
