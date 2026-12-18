"""CITATION.cff (read by GitHub) and .zenodo.json (the only file Zenodo reads when both exist) must say the same thing."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CFF = (ROOT / "CITATION.cff").read_text(encoding="utf-8")
ZEN = json.loads((ROOT / ".zenodo.json").read_text(encoding="utf-8"))


def _cff(key):
    m = re.search(rf"^{key}:\s*\"?(.*?)\"?\s*$", CFF, re.M)
    assert m, key
    return m.group(1)


def test_title_and_license_are_the_same():
    assert _cff("title") == ZEN["title"]
    assert _cff("license") == ZEN["license"]


def _cff_authors():
    block = re.search(r"^authors:\n((?:  .+\n)+)", CFF, re.M).group(1)
    return [re.split(r"(?m)^  - ", block)[i] for i in range(1, len(re.split(r"(?m)^  - ", block)))]


def test_authors_and_their_order_are_the_same():
    names = []
    for item in _cff_authors():
        fam = re.search(r"family-names:\s*(.+)", item).group(1).strip()
        giv = re.search(r"given-names:\s*(.+)", item).group(1).strip()
        names.append(f"{fam}, {giv}")
    assert names == [c["name"] for c in ZEN["creators"]]
    assert names == ["Cristaudo, Federico"]


def test_affiliation_and_orcid_are_in_both_or_in_neither():
    for item, c in zip(_cff_authors(), ZEN["creators"]):
        aff = re.search(r"affiliation:\s*\"?(.*?)\"?\s*$", item, re.M)
        assert c.get("affiliation") == (aff.group(1) if aff else None), "the affiliation is optional but must be in both files or in neither"
        orc = re.search(r"orcid:\s*\"https://orcid\.org/(\d{4}-\d{4}-\d{4}-\d{3}[\dX])\"", item)
        assert (orc.group(1) if orc else None) == c.get("orcid"), "write the ORCID in CITATION.cff AND in .zenodo.json (docs/zenodo.md, step 6)"


def test_keywords_are_the_same():
    block = re.search(r"^keywords:\n((?:  - .+\n)+)", CFF, re.M).group(1)
    assert {k.strip().lower() for k in re.findall(r"  - (.+)", block)} == {k.lower() for k in ZEN["keywords"]}


def test_zenodo_file_has_no_version_and_documents_the_site_instead_of_being_identical():
    assert "version" not in ZEN, "the version of the deposit comes from the tag of the release"
    rels = {r["identifier"]: r["relation"] for r in ZEN["related_identifiers"]}
    assert rels["https://mzcommons.github.io/mzlab/docs/"] == "isDocumentedBy"
    assert rels["https://mzcommons.github.io/mzlab/"] == "isSupplementedBy"
    assert "https://mzcommons.github.io/mzlab/docs/" in ZEN["description"]
    assert ZEN.get("language") == "eng"
