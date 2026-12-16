#!/usr/bin/env python3
"""Writes codemeta.json (CodeMeta 3.0) and docs/biotools.json (the entry to paste into bio.tools) from CITATION.cff and Cargo.toml.
`--check` exits 1 when a file is missing or differs (the CI and a pytest call it); without it the files are rewritten. Never edit them by hand.
Schemas: https://w3id.org/codemeta/3.0 and https://biotools.readthedocs.io/en/latest/api_usage_guide.html (the `biotoolsSchema` of bio.tools)."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CFF = ROOT / "CITATION.cff"
OUT = {"codemeta": ROOT / "codemeta.json", "biotools": ROOT / "docs" / "biotools.json"}
SYSTEMS = ["Linux", "macOS", "Windows"]
# input formats as EDAM terms where EDAM has one: mzML, Thermo RAW, SCIEX WIFF
FORMATS = [
    {"uri": "http://edamontology.org/format_3244", "term": "mzML"},
    {"uri": "http://edamontology.org/format_3712", "term": "Thermo RAW"},
    {"uri": "http://edamontology.org/format_3710", "term": "WIFF format"},
]


def _cff(text, key):
    m = re.search(rf"^{key}:\s*\"?(.*?)\"?\s*(?:#.*)?$", text, re.M)
    if not m:
        raise SystemExit(f"CITATION.cff has no {key}")
    return m.group(1)


def source():
    cff = CFF.read_text(encoding="utf-8")
    kw = re.search(r"^keywords:\n((?:  - .+\n)+)", cff, re.M).group(1)
    return {
        "name": "mzLab",
        "title": _cff(cff, "title"),
        "abstract": _cff(cff, "abstract"),
        "version": _cff(cff, "version"),
        "released": _cff(cff, "date-released"),
        "doi": _cff(cff, "doi"),
        "license": _cff(cff, "license"),
        "repo": _cff(cff, "repository-code"),
        "url": _cff(cff, "url"),
        "authors": authors(cff),
        "keywords": re.findall(r"  - (.+)", kw),
    }


def authors(cff):
    """The `authors:` entries of CITATION.cff in order: family, given and the ORCID when there is one."""
    block = re.search(r"^authors:\n((?:  .+\n)+)", cff, re.M).group(1)
    out = []
    for item in re.split(r"(?m)^  - ", block)[1:]:
        orcid = re.search(r"orcid:\s*\"(.+?)\"", item)
        out.append({"family": re.search(r"family-names:\s*(.+)", item).group(1).strip(),
                    "given": re.search(r"given-names:\s*(.+)", item).group(1).strip(),
                    "orcid": orcid.group(1) if orcid else None})
    return out


def codemeta(s):
    return {
        "@context": "https://w3id.org/codemeta/3.0",
        "@type": "SoftwareSourceCode",
        "name": s["name"],
        "description": s["abstract"],
        "version": s["version"],
        "dateModified": s["released"],
        "identifier": f"https://doi.org/{s['doi']}",
        "license": f"https://spdx.org/licenses/{s['license']}",
        "codeRepository": s["repo"],
        "url": s["url"],
        "operatingSystem": SYSTEMS,
        "applicationCategory": "Mass spectrometry",
        "keywords": s["keywords"],
        "author": [{"@type": "Person", **({"@id": a["orcid"]} if a["orcid"] else {}), "givenName": a["given"], "familyName": a["family"]}
                   for a in s["authors"]],
    }


def biotools(s):
    return {
        "name": s["name"],
        "description": s["abstract"],
        "homepage": s["url"],
        "version": [s["version"]],
        "toolType": ["Web application", "Desktop application", "Command-line tool"],
        "operatingSystem": SYSTEMS,
        "license": s["license"],
        "link": [{"url": s["repo"], "type": ["Repository"]}],
        "documentation": [{"url": s["url"] + "docs/", "type": ["User manual"]}],
        "function": [{"operation": [{"uri": "http://edamontology.org/operation_3214", "term": "Spectral analysis"}],
                      "input": [{"data": {"uri": "http://edamontology.org/data_2536", "term": "Mass spectrum"}, "format": FORMATS}]}],
        "credit": [{"name": f"{a['given']} {a['family']}", **({"orcidid": a["orcid"]} if a["orcid"] else {}), "typeEntity": "Person",
                    "typeRole": ["Developer"] if i == 0 else ["Contributor"]} for i, a in enumerate(s["authors"])],
        "publication": [{"doi": s["doi"], "type": ["Primary"]}],
        "topic": [{"uri": "http://edamontology.org/topic_3172", "term": "Metabolomics"}],
    }


def render():
    s = source()
    return {"codemeta": codemeta(s), "biotools": biotools(s)}


def text(doc):
    return json.dumps(doc, indent=2, ensure_ascii=False) + "\n"


def main(argv):
    docs, bad = render(), []
    for key, path in OUT.items():
        want = text(docs[key])
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != want:
                bad.append(str(path.relative_to(ROOT)))
        else:
            path.write_text(want, encoding="utf-8")
    if bad:
        print("out of step with CITATION.cff: " + ", ".join(bad) + "; run python3 tools/metadati_software.py", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
