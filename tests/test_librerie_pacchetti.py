"""tools/librerie_pacchetti.py: which MassBank records go into the public packages, the pieces and the catalog (with a stand-in for the Rust builder)."""
import hashlib
import json
import struct
import sys
import zipfile
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import librerie_pacchetti as lp  # noqa: E402


def record(acc, lic, mode="POSITIVE", ms="MS2", ion="ESI", peaks=True):
    body = ("PK$PEAK: m/z int. rel.int.\n  100.1 100 999\n  150.2 50 500\n//\n" if peaks else "//\n")
    return (f"ACCESSION: {acc}\nRECORD_TITLE: x; LC-ESI-QTOF; {ms}\nAUTHORS: A B\nLICENSE: {lic}\nCH$NAME: n{acc}\n"
            f"AC$MASS_SPECTROMETRY: MS_TYPE {ms}\nAC$MASS_SPECTROMETRY: ION_MODE {mode}\nAC$MASS_SPECTROMETRY: IONIZATION {ion}\n"
            f"MS$FOCUSED_ION: PRECURSOR_M/Z 200.1\nPK$NUM_PEAK: 2\n{body}")


RECORDS = {
    "Eawag/MSBNK-Eawag-1.txt": record("1", "CC BY"),
    "Eawag/MSBNK-Eawag-2.txt": record("2", "CC BY", mode="NEGATIVE"),
    "RIKEN/MSBNK-RIKEN-3.txt": record("3", "CC0"),
    "RIKEN/MSBNK-RIKEN-4.txt": record("4", "CC BY-SA", mode="NEGATIVE"),
    "KEIO/MSBNK-KEIO-5.txt": record("5", "CC BY-NC"),            # NC: never in the site
    "KEIO/MSBNK-KEIO-6.txt": record("6", "CC BY-NC-SA"),
    "BAFG/MSBNK-BAFG-7.txt": record("7", "dl-de/by-2-0"),        # the German data licence of the BfG records: kept, with its attribution
    "Eawag/MSBNK-Eawag-8.txt": record("8", "CC BY", ms="MS3"),    # not MS2
    "Eawag/MSBNK-Eawag-9.txt": record("9", "CC BY", ion="EI"),    # not ESI
    "Eawag/MSBNK-Eawag-10.txt": record("10", "CC BY", peaks=False),
    "Eawag/MSBNK-Eawag-11.txt": record("11", "CC BY", mode="NEGATIVE"),
    "Eawag/readme.txt": "not a record",
}


@pytest.fixture
def zip_path(tmp_path):
    p = tmp_path / "mb.zip"
    with zipfile.ZipFile(p, "w") as z:
        for k, v in RECORDS.items():
            z.writestr("MassBank-MassBank-data-abc/" + k, v)
    return p


def stand_in(tmp_path, size=0):
    """A «builder» that writes a .mzlib-like file: the header of the format and as many bytes as asked (to force several pieces)."""
    s = tmp_path / "fake_builder.py"
    s.write_text(
        "import sys, struct\n"
        "src, out = sys.argv[1], sys.argv[2]\n"
        "n = open(src, encoding='utf-8').read().count('\\n//')\n"
        f"h = b'MZLB' + struct.pack('<HHIIQII', 1, 1, n, 5, 2 * n, 0, 0) + struct.pack('<I', 0)\n"
        f"open(out, 'wb').write(h + b'x' * ({size} + n))\n")
    return [sys.executable, str(s)]


def test_only_esi_ms2_with_open_licences_are_kept(tmp_path, zip_path):
    out = tmp_path / "out"
    cat = lp.run(out, zip_path, stand_in(tmp_path))
    by = {x["id"]: x for x in cat["libraries"]}
    assert by["massbank-pos"]["spectra"] == 3 and by["massbank-neg"]["spectra"] == 3
    assert by["massbank-pos"]["licenses"] == {"CC BY": 1, "CC0": 1, "DL-DE-BY-2.0": 1}
    assert by["massbank-neg"]["licenses"] == {"CC BY": 2, "CC BY-SA": 1}
    assert by["massbank-pos"]["contributors"] == {"Eawag": 1, "RIKEN": 1, "BAFG": 1}
    for lib in cat["libraries"][:2]:
        assert "NC" not in json.dumps(lib["licenses"])


def test_the_german_data_licence_is_named_with_provider_licence_link_record_link_and_the_change(tmp_path, zip_path):
    out = tmp_path / "out"
    cat = lp.run(out, zip_path, stand_in(tmp_path))
    by = {x["id"]: x for x in cat["libraries"]}
    for lic in ("dl-de/by-2-0", "DL-DE-BY-2.0", "Data licence Germany - attribution - Version 2.0"):
        assert lp.licence_of(record("1", lic)) == lp.DLDE and lp.keep(record("1", lic)) == ("pos", lp.DLDE)
    text = (out / "massbank-pos" / "LICENSE.txt").read_text(encoding="utf-8")
    assert "BfG" in text and "MassBank Europe" in text and "Data licence Germany" in text
    assert "https://www.govdata.de/dl-de/by-2-0" in text and "RecordDisplay?id=<accession>" in text and "Changed by mzLab" in text
    assert "DL-DE-BY-2.0" in by["massbank-pos"]["license"]
    # a package without BfG records does not carry the German licence text
    assert "govdata" not in (out / "massbank-neg" / "LICENSE.txt").read_text(encoding="utf-8")


def test_the_unito_standards_are_a_package_of_their_own(tmp_path, zip_path):
    cat = lp.run(tmp_path / "out", zip_path, stand_in(tmp_path))
    u = {x["id"]: x for x in cat["libraries"]}["unito-standard"]
    assert u["spectra"] == 61 and u["licenses"] == {"CC BY": 61} and "Cristaudo" in u["attribution"]


def test_pieces_are_checked_and_rebuild_the_package(tmp_path, zip_path):
    out = tmp_path / "out"
    cat = lp.run(out, zip_path, stand_in(tmp_path, size=lp.PIECE * 2 + 1000))
    lib = {x["id"]: x for x in cat["libraries"]}["massbank-pos"]
    assert len(lib["pieces"]) == 3 and lib["pieces"][0]["size"] == lp.PIECE
    whole = hashlib.sha256()
    for p in lib["pieces"]:
        b = (out / p["file"]).read_bytes()
        assert len(b) == p["size"] and hashlib.sha256(b).hexdigest() == p["sha256"]
        whole.update(b)
    assert whole.hexdigest() == lib["sha256"] and sum(p["size"] for p in lib["pieces"]) == lib["size"]
    assert lib["reader_min"] == 1 and lib["peaks"] == 2 * lib["spectra"]


def test_the_catalog_file_and_the_external_sources(tmp_path, zip_path):
    out = tmp_path / "out"
    lp.run(out, zip_path, stand_in(tmp_path))
    cat = json.loads((out / "catalogo.json").read_text(encoding="utf-8"))
    assert cat["format"] == "libraries/2" and cat["piece"] == lp.PIECE
    assert {"gnps-cc0", "massbank-msp"} <= {e["id"] for e in cat["external"]}
    assert all(e["url"].startswith("https://") for e in cat["external"])
    modes = {f["id"]: f["mode"] for f in cat["sources"]}
    assert modes["massbank-pos"] == "site" and modes["massbank-msp"] == "external" and modes["mona-gcms"] == "link"
    site = [f for f in cat["sources"] if f["mode"] == "site"]
    assert {f["id"] for f in site} <= {p["id"] for p in cat["libraries"]} and all(f["sha256"] and f["size"] for f in site)
    assert len(lp.ZIP_SHA256) == 64 and lp.VERSION in lp.ZIP_URL


def test_a_wrong_download_hash_stops_the_build(tmp_path, monkeypatch):
    def fake(url, dest, want):
        dest.write_bytes(b"not the release")
        got = hashlib.sha256(dest.read_bytes()).hexdigest()
        raise SystemExit(f"{dest.name}: SHA-256 {got} is not the expected {want}")
    monkeypatch.setattr(lp, "download", fake)
    with pytest.raises(SystemExit):
        lp.run(tmp_path / "out", None, stand_in(tmp_path))


def test_an_unreachable_source_publishes_nothing_and_does_not_fail(tmp_path, monkeypatch, capsys):
    def offline(url, dest, want):
        raise ConnectionError("offline")
    monkeypatch.setattr(lp, "download", offline)
    assert lp.run(tmp_path / "out", None, stand_in(tmp_path)) is None
    assert "::warning::" in capsys.readouterr().out
    assert not (tmp_path / "out").exists()


def test_the_hand_written_catalog_passes_its_check_and_the_check_catches_mistakes():
    sources = lp.load_sources()
    assert lp.check_sources(sources) == []
    first = sources[0]
    for change, text in (({"mode": "site", "license": "CC-BY-NC-4.0"}, "free licence"), ({"mode": "external", "download": None}, "https download"),
                         ({"verified": None}, "date"), ({"id": sources[1]["id"]}, "repeated"), ({"sha256": "abc"}, "malformed")):
        bad = lp.check_sources([{**first, **change}, *sources[1:]])
        assert any(text in b for b in bad), (change, bad)
    assert lp.check_sources([{k: v for k, v in first.items() if k != "kind"}]) != []
