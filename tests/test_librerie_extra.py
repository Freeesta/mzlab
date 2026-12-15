"""tools/librerie_extra.py: which MSnLib and GNPS records go into the site packages, the licence on every record and in LICENSE.txt, the cache."""
import json
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import librerie_extra as ex  # noqa: E402
import librerie_pacchetti as lp  # noqa: E402

PEAKS = "91.0541 100\n119.0491 40\n"


def mgf(**kv):
    head = "\n".join(f"{k}={v}" for k, v in kv.items())
    return f"BEGIN IONS\n{head}\n{PEAKS}END IONS\n\n"


def msnlib_file(tmp_path, pol):
    p = tmp_path / f"20250101_testlib_{pol}_ms2.mgf"
    p.write_text(
        mgf(NAME="Alpha", PEPMASS="180.1019", MSLEVEL="2", SPECTYPE="ALL_ENERGIES", INCHIKEY="AAAAAAAAAAAAAA-BBBBBBBBBB-N")
        + mgf(NAME="Alpha", PEPMASS="180.1019", MSLEVEL="2", SPECTYPE="SAME_ENERGY")            # one energy: left out
        + mgf(NAME="Alpha", PEPMASS="180.1019", MSLEVEL="2", SPECTYPE="ALL_MSN_TO_PSEUDO_MS2")  # pseudo MS2: left out
        + mgf(NAME="Alpha", PEPMASS="91.0541", MSLEVEL="3", SPECTYPE="ALL_ENERGIES")            # MS3: left out
        + mgf(NAME="Beta", PEPMASS="200.1", MSLEVEL="2", SPECTYPE="ALL_ENERGIES"), encoding="utf-8")
    return p


def gnps_file(tmp_path):
    p = tmp_path / "GNPS-LIBRARY.mgf"
    p.write_text(
        mgf(NAME="Gamma", PEPMASS="250.2", IONMODE="Positive", LIBRARYQUALITY="1", MSLEVEL="2")
        + mgf(NAME="Gamma", PEPMASS="250.2", IONMODE="Positive", LIBRARYQUALITY="1", MSLEVEL="2")  # repeat: kept here, merged by the builder
        + mgf(NAME="Delta", PEPMASS="300.3", IONMODE="Negative", LIBRARYQUALITY="3", LICENSE="CC0")
        + mgf(NAME="Eps", PEPMASS="310.3", IONMODE="Positive", LIBRARYQUALITY="10")                 # quality outside 1-3: left out
        + mgf(NAME="Zeta", PEPMASS="0", IONMODE="Positive", LIBRARYQUALITY="1")                      # no precursor: left out
        + mgf(NAME="Eta", PEPMASS="320.3", LIBRARYQUALITY="1"), encoding="utf-8")                    # no polarity: left out
    return p


def stand_in(tmp_path):
    """A «builder» that writes a .mzlib-like header with the number of records it was given (and notes the arguments)."""
    s = tmp_path / "fake_builder.py"
    s.write_text(
        "import sys, struct\n"
        "a = [x for x in sys.argv[1:] if not x.startswith('--')]\n"
        "src, out = a[0], a[1]\n"
        f"open({str(tmp_path / 'calls.txt')!r}, 'a').write(src.replace(chr(92), '/').rsplit('/', 1)[-1] + ' ' + ' '.join(x for x in sys.argv[1:] if x.startswith('--')) + '\\n')\n"
        "t = open(src, encoding='utf-8').read()\n"
        "n = t.count('END IONS') or t.count('\\n//')\n"
        "h = b'MZLB' + struct.pack('<HHIIQII', 2, 1, n, 5, 2 * n, 0, 0) + struct.pack('<I', 0)\n"
        "open(out, 'wb').write(h + b'x' * n)\n")
    return [sys.executable, str(s)]


def test_only_merged_ms2_of_msnlib_and_measured_cc0_of_gnps_are_kept(tmp_path):
    src = {"msnlib": [msnlib_file(tmp_path, "pos"), msnlib_file(tmp_path, "neg")], "gnps": [gnps_file(tmp_path)]}
    prov = ex.prepare(tmp_path / "cache", src)["packages"]
    assert {k: v["records"] for k, v in prov.items()} == {"msnlib-pos": 2, "msnlib-neg": 2, "gnps-pos": 2, "gnps-neg": 1}
    assert prov["msnlib-pos"]["licence"] == "CC-BY-4.0" and prov["gnps-pos"]["licence"] == "CC0-1.0"
    text = (tmp_path / "cache" / "msnlib-pos.mgf").read_text(encoding="utf-8")
    assert text.count("BEGIN IONS") == 2 and "SAME_ENERGY" not in text and "PSEUDO" not in text and "MSLEVEL=3" not in text
    assert text.count("LICENSE=CC-BY-4.0") == 2
    neg = (tmp_path / "cache" / "gnps-neg.mgf").read_text(encoding="utf-8")
    assert "LICENSE=CC0\n" in neg and "LICENSE=CC0-1.0" not in neg     # a record's own licence line is kept, never doubled
    assert all(len(f["sha256"]) == 64 for f in prov["gnps-pos"]["sources"])


def test_the_packages_carry_their_licence_and_are_built_with_repeats_merged(tmp_path):
    zp = tmp_path / "mb.zip"
    with zipfile.ZipFile(zp, "w") as z:
        z.writestr("x/readme.txt", "no records")
    src = {"msnlib": [msnlib_file(tmp_path, "pos")], "gnps": [gnps_file(tmp_path)]}
    out = tmp_path / "out"
    cat = lp.run(out, zp, stand_in(tmp_path), extra_cache=tmp_path / "cache", extra_sources=src)
    by = {x["id"]: x for x in cat["libraries"]}
    assert {"msnlib-pos", "gnps-pos", "gnps-neg"} <= set(by) and "msnlib-neg" not in by
    assert by["msnlib-pos"]["licenses"] == {"CC-BY-4.0": 2} and by["msnlib-pos"]["license"] == "CC BY 4.0"
    assert by["gnps-pos"]["version"].startswith("snapshot ")
    for lib in cat["libraries"]:
        lic = (out / lib["license_file"]).read_text(encoding="utf-8")
        assert "converted and merged by mzLab" in lic and lib["name"] in lic
    assert "creativecommons.org/licenses/by/4.0" in (out / "msnlib-pos" / "LICENSE.txt").read_text(encoding="utf-8")
    assert "publicdomain/zero" in (out / "gnps-pos" / "LICENSE.txt").read_text(encoding="utf-8")
    site = {f["id"]: f for f in cat["sources"] if f["mode"] == "site"}
    assert site["gnps-pos"]["size"] == by["gnps-pos"]["size"] and "msnlib-neg" not in site
    # the extra packages go through the builder with --dedup, MassBank and the lab standards without
    calls = dict(line.split(" ", 1) for line in (tmp_path / "calls.txt").read_text().splitlines())
    assert calls["gnps-pos.mgf"].strip() == "--dedup" and calls["msnlib-pos.mgf"].strip() == "--dedup" and calls["unito.txt"].strip() == ""
    assert json.loads((out / "catalogo.json").read_text(encoding="utf-8"))["libraries"][-1]["id"] == "gnps-neg"


def test_the_cache_is_reused_and_a_new_pin_rebuilds_it(tmp_path, monkeypatch):
    cache = tmp_path / "cache"
    ex.prepare(cache, {"msnlib": [msnlib_file(tmp_path, "pos")], "gnps": []})
    calls = []
    monkeypatch.setattr(ex, "_prepare_one", lambda *a: calls.append(a) or {})
    assert ex.prepare(cache)["packages"]["msnlib-pos"]["records"] == 2 and not calls
    monkeypatch.setattr(ex, "pin", lambda: "other")
    ex.prepare(cache)
    assert len(calls) == 2


def test_an_unreachable_source_only_warns(tmp_path, monkeypatch, capsys):
    def offline(*a, **k):
        raise ConnectionError("offline")
    monkeypatch.setattr(ex, "msnlib_files", offline)
    monkeypatch.setattr(ex, "fetch", offline)
    prov = ex.prepare(tmp_path / "cache")
    assert prov["packages"] == {} and capsys.readouterr().out.count("::warning::") == 2
    assert not (tmp_path / "cache" / "complete").exists()      # not cached by the CI: the next build tries again


def test_the_log_counts_how_many_records_give_a_key_an_inchi_or_a_smiles(tmp_path, capsys):
    p = tmp_path / "GNPS-LIBRARY.mgf"
    p.write_text(
        mgf(NAME="A", PEPMASS="250.2", IONMODE="Positive", LIBRARYQUALITY="1", INCHI="InChI=1S/H2O/h1H2", SMILES="O")
        + mgf(NAME="B", PEPMASS="260.2", IONMODE="Positive", LIBRARYQUALITY="1", INCHI="N/A", INCHIKEY="XLYOFNOQVPJJNP-UHFFFAOYSA-N")
        + mgf(NAME="C", PEPMASS="270.2", IONMODE="Positive", LIBRARYQUALITY="1", INCHI="InChI=N/A", SMILES="N/A"), encoding="utf-8")
    prov = ex.prepare(tmp_path / "cache", {"msnlib": [], "gnps": [p]})
    f = prov["fields"]["gnps"]
    assert (f["kept"], f["with_key"], f["with_inchi"], f["with_smiles"]) == (3, 1, 1, 1)
    assert f["fields"]["INCHI"] == 3
    assert "with an InChIKey 1, an InChI 1, a SMILES 1" in capsys.readouterr().out


def test_a_single_byte_character_in_a_name_is_kept_not_replaced(tmp_path):
    """Old GNPS exports write «²» as the byte 0xB2: it is read as Windows-1252, never turned into U+FFFD."""
    p = tmp_path / "GNPS-LIBRARY.mgf"
    p.write_bytes(mgf(NAME="ring[7.6.1.0²]", PEPMASS="250.2", IONMODE="Positive", LIBRARYQUALITY="1").encode("latin-1"))
    outs = {"pos": open(tmp_path / "p.mgf", "w", encoding="utf-8"), "neg": open(tmp_path / "n.mgf", "w", encoding="utf-8")}
    ex.filter_file(p, outs, lambda f, rec: True, "CC0-1.0", None, {})
    for o in outs.values():
        o.close()
    assert "NAME=ring[7.6.1.0²]" in (tmp_path / "p.mgf").read_text(encoding="utf-8")


def test_a_cr_only_file_is_split_into_lines(tmp_path):
    p = tmp_path / "GNPS-LIBRARY.mgf"
    p.write_bytes(mgf(NAME="Mac", PEPMASS="250.2", IONMODE="Positive", LIBRARYQUALITY="1").replace("\n", "\r").encode("utf-8"))
    outs = {"pos": open(tmp_path / "p.mgf", "w", encoding="utf-8"), "neg": open(tmp_path / "n.mgf", "w", encoding="utf-8")}
    n = ex.filter_file(p, outs, lambda f, rec: True, "CC0-1.0", None, {})
    for o in outs.values():
        o.close()
    assert n == 1
