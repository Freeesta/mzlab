"""GC-EI records of the MS-DIAL public GC-MS library (VS3, Kovats RI) and of MoNA for the merged `mzlab-ei` package (issue #5283, LIB-EI-PACK-MSDIAL).

Both sources are MSP files. A record goes into the package only when all of this holds, and every other record is only counted:
- its own licence is CC0, CC BY or CC BY-SA (`LICENSE:` or, for MoNA, a `license=` in the comments); NC, no licence and unknown texts stay out;
- it has no precursor, a positive ion mode, peaks, and it says EI or gives a retention index (the engine reads exactly these as GC-EI, see `crates/mzlab-lib/src/parse/rec.rs`).
The kept records are written unchanged except for one `LICENSE:` line when only the comments name the licence, so each spectrum keeps its own licence.
"""
from __future__ import annotations

import hashlib
import io
import json
import re
import zipfile
from pathlib import Path

MSDIAL_FILE = "GCMS DB-Public-KovatsRI-VS3.msp"
MSDIAL_URL = "https://zenodo.org/records/10951913/files/GCMS%20DB-Public-KovatsRI-VS3.msp?download=1"
MSDIAL_MD5 = "34c20f2d8fbfb21c53b44e7ebab6b1ad"
MONA_URL = "https://mona.fiehnlab.ucdavis.edu/rest/downloads/retrieve/a09f9652-c7bc-48b2-9dd9-0dc4343bb360"
FREE = ("CC0", "CC BY", "CC BY-SA")
RULES = "2"                                            # raise when a rule below changes: the CI cache starts again
LICENCE_KEY = re.compile(r"(?:^|[ \t\"';,])licen[cs]e[ \t]*[=:][ \t]*\"?([^\"';,\n]+)", re.I)
PRECURSOR_KEYS = ("precursormz", "precursor", "pepmass", "precursorm/z")
RI_KEYS = ("retentionindex", "ri", "kovats", "kovatsri", "kovatsretentionindex")
ION_KEYS = ("ionization", "ionizationtype", "ionisation")
MODE_KEYS = ("ionmode", "polarity", "ionizationmode")
ADDUCT_KEYS = ("precursortype", "adduct")
NEGATION = re.compile(r"\b(not|no|non|never|without|except|unless|exclud\w*|forbidden|prohibited)\b", re.I)
GRANT = re.compile(r"(cc ?0|cc zero|cc ?by|by( |$)|creative commons|attribution|public domain)")


def classify(text: str | None) -> str:
    """The licence class of a record's licence text: one of CC0, CC BY, CC BY-SA, dl-de/by-2-0, `NC`, `other: <text>` or `none`."""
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


def licence_text(rec: str) -> str | None:
    """The licence a record names: its `LICENSE:` line, else a `license=` inside another field (MoNA writes it in the comments)."""
    m = re.search(r"^[ \t]*(?:LICENSE|LICENCE)[ \t]*[:=][ \t]*(.+)$", rec, re.M | re.I) or LICENCE_KEY.search(rec)
    return m.group(1) if m else None


def split_msp(text: str):
    """The records of an MSP file: blocks of text separated by blank lines, and a `Name:` line always starts a record (the engine does the same)."""
    for part in re.split(r"\n\s*\n|\n(?=[ \t]*Name[ \t]*:)", text, flags=re.I):
        if part.strip():
            yield part


def header(rec: str) -> dict[str, str]:
    """The `Key: value` lines before the peaks, keys as the engine reads them: lower case without spaces, `_` or `-` (`Retention_index` -> `retentionindex`)."""
    out: dict[str, str] = {}
    for line in rec.splitlines():
        if re.match(r"\s*num[ _]?peaks\s*[:=]", line, re.I):
            break
        k, sep, v = line.partition(":")
        if sep:
            out.setdefault(re.sub(r"[\s_\-]+", "", k.strip().lower()), v.strip())
    return out


def number(v: str | None) -> float:
    try:
        return float((v or "").split()[0])
    except (ValueError, IndexError):
        return 0.0


def has_peaks(rec: str) -> bool:
    lines = rec.splitlines()
    for i, line in enumerate(lines):
        if re.match(r"\s*num[ _]?peaks\s*[:=]", line, re.I):
            return any(s[:1].isdigit() for s in lines[i + 1:])
    return False


def is_ei(h: dict[str, str]) -> bool:
    """The engine reads a record without precursor as GC-EI only when an ionization field says EI or a retention index is given."""
    if any(re.match(r"ei\b|electron", h.get(k, "").lower()) for k in ION_KEYS):
        return True
    return any(number(h.get(k)) > 0 for k in RI_KEYS)


def affirmative(text: str | None) -> bool:
    """True when the licence text opens with a grant (CC0, CC BY, CC BY-SA, public domain) and denies nothing: «Not public domain» is not a grant."""
    t = re.sub(r"[^a-z0-9]+", " ", (text or "").lower()).strip()
    return bool(GRANT.match(t)) and not NEGATION.search(t)


def polarity(h: dict[str, str]) -> int:
    """+1, -1 or 0 (unknown) as the engine reads it: the mode field, else the adduct, else the sign of the charge."""
    for k in MODE_KEYS:
        v = h.get(k, "").strip().lower()
        if v[:3] in ("pos", "p") or v == "+":
            return 1
        if v[:3] in ("neg", "n") or v == "-":
            return -1
    for k in (*ADDUCT_KEYS, "charge"):
        v = h.get(k, "").strip()
        if v.endswith("+"):
            return 1
        if v.endswith("-"):
            return -1
    return 0


def verdict(rec: str) -> tuple[str, str | None]:
    """(`keep`, licence class) for a record that goes into the package, else (reason it stays out, licence class or None)."""
    text = licence_text(rec)
    lic = classify(text)
    if lic not in FREE:
        return ("licence " + lic.split(":")[0]), lic
    if not affirmative(text):
        return "licence not a clear grant", lic
    h = header(rec)
    if any(number(h.get(k)) > 0 for k in PRECURSOR_KEYS):
        return "has a precursor", lic
    pol = polarity(h)
    if pol != 1:
        return ("negative mode" if pol < 0 else "no polarity"), lic
    if not is_ei(h):
        return "not EI", lic
    return ("keep", lic) if has_peaks(rec) else ("no peaks", lic)


def with_licence(rec: str, text: str) -> str:
    """The record, with a `LICENSE:` line carrying the licence text it names when it had none of its own (MoNA: only in the comments)."""
    if re.search(r"^[ \t]*(?:LICENSE|LICENCE)[ \t]*[:=]", rec, re.M | re.I):
        return rec
    lines = rec.splitlines()
    for i, line in enumerate(lines):
        if re.match(r"\s*num[ _]?peaks\s*[:=]", line, re.I):
            return "\n".join(lines[:i] + [f"LICENSE: {text.strip()}"] + lines[i:])
    return rec


def decode(raw: bytes) -> str:
    """UTF-8, else Windows-1252 line by line (old MSP exports write one-byte accents)."""
    out = []
    for line in raw.splitlines():
        try:
            out.append(line.decode("utf-8"))
        except UnicodeDecodeError:
            out.append(line.decode("cp1252", "replace"))
    return "\n".join(out) + "\n"


def texts(path: Path):
    """The MSP texts of a download: the file itself or every `.msp`/`.txt` inside a zip."""
    data = path.read_bytes()
    if data[:2] == b"PK":
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            for info in z.infolist():
                if not info.is_dir() and info.filename.lower().endswith((".msp", ".txt")):
                    yield decode(z.read(info))
    else:
        yield decode(data)


def filter_file(src: Path, out, counts: dict) -> int:
    """Writes the kept records of `src` to `out`; `counts` gets the kept licences and the reasons for the others. Returns how many were kept."""
    n = 0
    for text in texts(src):
        for rec in split_msp(text):
            why, lic = verdict(rec)
            if why != "keep":
                counts["left_out"][why] = counts["left_out"].get(why, 0) + 1
                continue
            out.write(with_licence(rec.strip("\n"), licence_text(rec) or lic) + "\n\n")
            counts["licences"][lic] = counts["licences"].get(lic, 0) + 1
            n += 1
    return n


def pin() -> str:
    return hashlib.sha256(" ".join([MSDIAL_URL, MSDIAL_MD5, MONA_URL, *FREE, RULES]).encode()).hexdigest()[:20]


def _one(pid: str, name: str, todo: list[tuple[str, str | None, str | None, Path | None]], cache: Path, fetch) -> dict:
    out_name = f"{pid}.msp"
    counts: dict = {"licences": {}, "left_out": {}}
    files = []
    with open(cache / out_name, "w", encoding="utf-8", newline="\n") as out:
        for fname, url, md5, path in todo:
            tmp = cache / ("download-" + fname.replace("/", "_"))
            if path is None:
                print(f"downloading {fname}")
                sha = fetch(url, tmp, md5)
                path = tmp
            else:
                sha = hashlib.sha256(path.read_bytes()).hexdigest()
            files.append({"file": fname, "sha256": sha, "kept": filter_file(path, out, counts)})
            if path == tmp:
                tmp.unlink()
    kept = sum(f["kept"] for f in files)
    print(f"{name}: {kept} records kept {counts['licences']}; left out {counts['left_out']}")
    return {"file": out_name, "records": kept, "licence": "CC-BY-SA-4.0", "sources": files, "licences": counts["licences"], "left_out": counts["left_out"]}


def prepare(cache: Path, fetch, local: dict | None = None) -> dict:
    """The kept GC-EI records of MS-DIAL (`msdial-ei`) and MoNA (`mona-ei`) as MSP files in `cache`, and their provenance by package id.
    Reused when the cache holds a finished build of the same pin. `local` ({"msdial": [paths], "mona": [paths]}) replaces the download in tests.
    A source that cannot be read only warns: the package is built from the other sources."""
    cache.mkdir(parents=True, exist_ok=True)
    prov_path, mark = cache / "provenance-ei.json", cache / "complete-ei"
    if local is None and prov_path.is_file() and mark.is_file() and mark.read_text(encoding="utf-8").strip() == pin():
        return json.loads(prov_path.read_text(encoding="utf-8"))
    mark.unlink(missing_ok=True)
    sources = (
        ("msdial-ei", "MS-DIAL GC-EI", [(MSDIAL_FILE, MSDIAL_URL, MSDIAL_MD5, None)] if local is None else [(p.name, None, None, p) for p in local.get("msdial", [])]),
        ("mona-ei", "MoNA GC-MS", [("mona-gcms.zip", MONA_URL, None, None)] if local is None else [(p.name, None, None, p) for p in local.get("mona", [])]),
    )
    packages, ok = {}, True
    for pid, name, todo in sources:
        if not todo:
            continue
        try:
            packages[pid] = _one(pid, name, todo, cache, fetch)
        except (ConnectionError, OSError, ValueError, zipfile.BadZipFile, SystemExit) as e:    # SystemExit: a checksum that does not match
            ok = False
            print(f"::warning::{pid} not built: {e}")
    prov_path.write_text(json.dumps(packages, indent=1) + "\n", encoding="utf-8")
    if ok and local is None:
        mark.write_text(pin() + "\n", encoding="utf-8")
    return packages
