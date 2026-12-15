"""tools/librerie_audit.py: the licence classes and the EI/ESI split of MSP, MGF and MassBank records."""
import io
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import librerie_audit as au  # noqa: E402


def test_licence_classes():
    c = au.classify
    assert c("CC0") == c("CC0 1.0 Universal") == "CC0"
    assert c("CC BY 4.0") == c("CC-BY-4.0") == c("CC BY") == "CC BY"
    assert c("CC BY-SA 4.0") == c("CC-BY-SA-4.0") == "CC BY-SA"
    assert c("CC BY-NC 4.0") == c("CC BY-NC-SA") == c("CC-BY-NC-ND-4.0") == "NC"
    assert c("dl-de/by-2-0") == c("Data licence Germany - attribution - Version 2.0") == "dl-de/by-2-0"
    assert c("CC BY 4.0 licence") == "CC BY" and c("CC BY-NC-SA 4.0 licence") == "NC"
    assert c("") == c(None) == c("   ") == "none"
    assert c("All rights reserved").startswith("other: ")


def test_msp_records_are_split_by_kind_and_licence():
    text = ("Name: A\nPrecursorMZ: 300.1\nLicense: CC BY 4.0\nNum Peaks: 1\n100 10\n\n"
            "Name: B\nIonization: EI\nRetentionIndex: 900\nComments: \"license=CC BY-NC 4.0\"\nNum Peaks: 1\n50 10\n\n"
            "Name: C\nRI: 1000\nNum Peaks: 1\n50 10\n")
    t = au.new_tally()
    au.audit_text(text, t)
    assert t["records"][("ESI/other with precursor", "CC BY")] == 1
    assert t["records"][("EI/no precursor", "NC")] == 1
    assert t["records"][("EI/no precursor", "none")] == 1
    assert "Name" in t["keys"]


def test_mgf_and_massbank_text():
    t = au.new_tally()
    au.audit_text("BEGIN IONS\nPEPMASS=250.2\nLICENSE=CC0\n100 5\nEND IONS\n\nBEGIN IONS\nNAME=x\n100 5\nEND IONS\n", t)
    assert t["records"][("ESI/other with precursor", "CC0")] == 1
    assert t["records"][("no precursor, not EI", "none")] == 1
    mb = "ACCESSION: MSBNK-X-1\nLICENSE: CC BY-SA\nAC$MASS_SPECTROMETRY: IONIZATION EI\nPK$PEAK: m/z int. rel.int.\n  50 10 999\n//\n"
    t = au.new_tally()
    au.audit_text(mb, t)
    assert t["records"][("EI/no precursor", "CC BY-SA")] == 1


def test_zip_and_report(tmp_path):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        z.writestr("a.msp", "Name: A\nPrecursorMZ: 300.1\nLicense: CC BY 4.0\nNum Peaks: 1\n100 10\n")
    f = tmp_path / "x.zip"
    f.write_bytes(buf.getvalue())
    t = au.new_tally()
    au.audit_blob(f.name, f.read_bytes(), t)
    out = au.render("x.zip", t)
    assert "| ESI/other with precursor | CC BY | 1 |" in out
    assert "Free licence (could be shipped): 1 of 1 records." in out
