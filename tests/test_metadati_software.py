"""codemeta.json and docs/biotools.json are generated from CITATION.cff; a changed version there must fail the check."""
import importlib.util
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("metadati_software", ROOT / "tools" / "metadati_software.py")
meta = importlib.util.module_from_spec(spec)
spec.loader.exec_module(meta)


def test_files_are_in_step():
    assert meta.main(["--check"]) == 0


def test_a_new_version_in_citation_makes_the_check_fail(tmp_path, monkeypatch):
    cff = (ROOT / "CITATION.cff").read_text(encoding="utf-8")
    fake = tmp_path / "CITATION.cff"
    fake.write_text(re.sub(r'(?m)^version: ".*"', 'version: "9.9.9"', cff), encoding="utf-8")
    monkeypatch.setattr(meta, "CFF", fake)
    assert meta.main(["--check"]) == 1


def test_citation_fields_reach_both_files():
    docs = meta.render()
    assert docs["codemeta"]["identifier"].endswith("10.5281/zenodo.24946752")
    assert docs["biotools"]["publication"][0]["doi"] == "10.5281/zenodo.24946752"
    assert "mzCommons/mzlab" in docs["codemeta"]["codeRepository"]
