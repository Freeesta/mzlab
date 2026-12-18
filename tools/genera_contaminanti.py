#!/usr/bin/env python3
"""Builds `static/contaminanti/chiavi.json`: the InChIKey skeletons (first block, 14 letters) and the category of the open LC-MS contaminant compendium
https://github.com/aquachdb/lcms-contaminants (CONT-IKEYS, #5238). Never committed: the Pages and release builds run it.

    python tools/genera_contaminanti.py --out site/static/contaminanti/chiavi.json [--source contaminants.tsv]

The table is fetched at a pinned commit and checked against its SHA-256; a different file stops the build. Only the skeleton and the category are kept (no name, no mass,
no reference): the compendium offers its compilation under CC BY 4.0, and the tables it was built from keep their own terms (its LICENSE-DATA.md).
A listed skeleton says «this compound is a known background ion»; it hides and demotes nothing.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import re
import sys
import urllib.request
from pathlib import Path

COMMIT = "b5472281f858250dd11300e592df11e788f41ea2"
TSV_SHA256 = "4a220c38e8a81eee81c729ea27df4e7aa6630e6615215ff78123304800f203e9"
URL = f"https://raw.githubusercontent.com/aquachdb/lcms-contaminants/{COMMIT}/data/contaminants.tsv"
FORMAT = "contaminants/1"
SKEL = re.compile(r"^[A-Z]{14}$")
MIN_SKELETONS = 800                       # 881 at the pinned commit; far fewer means the columns moved


def fetch() -> bytes:
    req = urllib.request.Request(URL, headers={"User-Agent": "mzlab-ci"})
    with urllib.request.urlopen(req, timeout=120) as r:
        return r.read()


def build(data: bytes) -> dict:
    got = hashlib.sha256(data).hexdigest()
    if got != TSV_SHA256:
        raise SystemExit(f"contaminants.tsv has SHA-256 {got}, the pinned one is {TSV_SHA256}")
    rows = csv.DictReader(io.StringIO(data.decode("utf-8")), dialect=csv.excel_tab)
    cats: dict[str, set[str]] = {}
    for row in rows:
        k = (row.get("inchikey_skeleton") or "").strip()
        if SKEL.match(k):
            cats.setdefault(k, set()).add((row.get("category") or "").strip())
    if len(cats) < MIN_SKELETONS:
        raise SystemExit(f"only {len(cats)} skeletons: the columns of the compendium changed")
    return {
        "format": FORMAT,
        "source": "https://github.com/aquachdb/lcms-contaminants",
        "commit": COMMIT,
        "licence": "CC BY 4.0 (the compilation and its annotations; the tables it was built from keep their own terms)",
        "attribution": "Quach A. LC-MS Contaminant Finder. https://github.com/aquachdb/lcms-contaminants. Reduced by mzLab to the InChIKey skeleton and the category.",
        "entries": [[k, sorted(c for c in cats[k] if c)] for k in sorted(cats)],
    }


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--source", type=Path, help="an already downloaded contaminants.tsv (checked against the pinned SHA-256)")
    a = ap.parse_args()
    doc = build(a.source.read_bytes() if a.source else fetch())
    a.out.parent.mkdir(parents=True, exist_ok=True)
    a.out.write_text(json.dumps(doc, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{a.out}: {len(doc['entries'])} skeletons from commit {COMMIT[:8]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
