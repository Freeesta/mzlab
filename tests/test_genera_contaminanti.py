"""CONT-IKEYS (tools/genera_contaminanti.py): the pinned table is checked, only skeleton and category are kept."""
import hashlib
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import genera_contaminanti as g  # noqa: E402


def table(n: int) -> bytes:
    rows = ["mz\tcontaminant_name\tcategory\tinchikey_skeleton\tpubchem_cid"]
    for i in range(n):
        k = "".join(chr(65 + (i // 26 ** j) % 26) for j in range(14))
        rows.append(f"100.{i}\tname {i}\tplasticizer\t{k}\t{i}")
    rows.append("100.1\tduplicate\tsolvent\t" + "".join(chr(65 + (0 // 26 ** j) % 26) for j in range(14)) + "\t1")
    rows.append("100.2\tno key\tsolvent\t\t2")
    return "\n".join(rows).encode()


def test_a_wrong_file_stops_the_build(monkeypatch):
    with pytest.raises(SystemExit, match="pinned"):
        g.build(table(900))


def test_only_skeleton_and_category_are_kept(monkeypatch):
    data = table(900)
    monkeypatch.setattr(g, "TSV_SHA256", hashlib.sha256(data).hexdigest())
    doc = g.build(data)
    assert doc["format"] == "contaminants/1" and len(doc["entries"]) == 900
    first = doc["entries"][0]
    assert first[1] == ["plasticizer", "solvent"] and len(first[0]) == 14       # the duplicate adds its category; the row with no key is left out
    assert "name" not in str(doc["entries"]) and "CC BY 4.0" in doc["licence"]


def test_too_few_skeletons_stops_the_build(monkeypatch):
    data = table(10)
    monkeypatch.setattr(g, "TSV_SHA256", hashlib.sha256(data).hexdigest())
    with pytest.raises(SystemExit, match="columns"):
        g.build(data)
