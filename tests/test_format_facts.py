"""tools/format_facts.py on synthetic files only: the facts it must print and the names, paths and values it must never print."""
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import cfb_write  # noqa: E402

TOOL = str(ROOT / "tools" / "format_facts.py")
SECRET = "Zorbalex"  # stands for a sample, person or compound name that must never appear


def run(*paths):
    return subprocess.run([sys.executable, "-I", TOOL, *map(str, paths)], capture_output=True, text=True)


def counted(s):
    b = s.encode("utf-16le")
    return struct.pack("<H", len(b)) + b


def thermo(version, bad_magic=False):
    h = struct.pack("<H", 0xA101 if not bad_magic else 0x0000) + "Finnigan\0".encode("utf-16le") + bytes(16) + struct.pack("<I", version)
    return h + bytes(200)


def exp_header(code):
    h = bytearray(180)
    struct.pack_into("<I", h, 122, code)
    return bytes(h)


def mass_range(names):
    out = bytearray(32) + struct.pack("<II", 1, len(names)) + struct.pack("<ffffIH", 50.0, 300.0, 0.06, 0.1, 0, 0)
    for n in names:
        out += counted(n) + struct.pack("<fff", 1.0, 1.0, 0.0)
    return bytes(out)


def make_wiff(path, secret=SECRET):
    base = "MethodSubtree/Method1/DeviceMethod0/Period0/Experiment{}/"
    cfb_write.write({
        "SampleSubtree/Sample1/Idx": bytes(86),
        "SampleSubtree/Sample2/Idx": bytes(86),
        "SampleSubtree/Sample3/Idx": bytes(86),
        "SampleSubtree/Sample1/SampleDABE/DATA": counted(secret) + counted("Vial 7"),
        "SampleSubtree/Sample1/Log": ("Operator: " + secret).encode(),
        base.format(0) + "ExperimentHeader": exp_header(15),
        base.format(1) + "ExperimentHeader": exp_header(11),
        base.format(0) + "MassRangeEx/MassRangeEx": mass_range(["DP", "CE", "FT"]),
        base.format(1) + "MassRangeEx/MassRangeEx": mass_range(["DP", "CE", "Q1RES"]),
    }, path)


def test_thermo_versions_counted_never_named(tmp_path):
    d = tmp_path / f"{SECRET}_project"
    d.mkdir()
    (d / f"{SECRET}_a.raw").write_bytes(thermo(66))
    (d / "b.raw").write_bytes(thermo(66))
    (d / "c.raw").write_bytes(thermo(64))
    (d / "d.raw").write_bytes(thermo(1, bad_magic=True))
    (d / "dir.raw").mkdir()
    r = run(d)
    assert r.returncode == 0, r.stderr
    assert "version 66  x2" in r.stdout and "version 64  x1" in r.stdout and "not a Thermo header  x1" in r.stdout, r.stdout
    assert ".raw directory (not a Thermo file)  x1" in r.stdout
    assert SECRET not in r.stdout and str(tmp_path) not in r.stdout


def test_wiff_counts_and_fields(tmp_path):
    make_wiff(tmp_path / f"{SECRET}.wiff")
    (tmp_path / f"{SECRET}.wiff.scan").write_bytes(b"x")
    r = run(tmp_path)
    assert r.returncode == 0, r.stderr
    out = r.stdout
    assert "3 samples  x1" in out and "2 experiments in a method  x1" in out, out
    assert "scan type code 15  x1" in out and "scan type code 11  x1" in out, out
    assert "scan type code 15: parameter id FT  x1" in out and "scan type code 11: parameter id Q1RES  x1" in out, out
    assert "Experiment#/MassRangeEx/MassRangeEx" in out and ".wiff.scan companion present" in out, out
    assert SECRET not in out and "Vial" not in out and "Operator" not in out, out


def test_wiff2_and_damaged_wiff_do_not_crash(tmp_path):
    (tmp_path / "a.wiff2").write_bytes(b"SQLite format 3\0" + bytes(50))
    (tmp_path / "b.wiff").write_bytes(b"not a container")
    r = run(tmp_path)
    assert r.returncode == 0, r.stderr
    assert "container: SQLite  x1" in r.stdout and "could not be read as an OLE2 container  x1" in r.stdout, r.stdout


def test_biotransformer_header_only(tmp_path):
    # newline="\n": text mode would write CRLF on Windows, and the line ending is part of what is checked
    (tmp_path / "out.csv").write_text("Metabolite ID,SMILES,Molecular formula,Major Isotope Mass,Reaction\n" + f"{SECRET}_1,CCO,C2H6O,46.04,x\n", newline="\n")
    (tmp_path / "other.csv").write_text("a,b\n1,2\n")
    r = run(tmp_path)
    assert r.returncode == 0, r.stderr
    assert "[comma] metabolite id | smiles | molecular formula | major isotope mass | reaction  x1" in r.stdout, r.stdout
    assert "5 columns, delimiter comma, unquoted header, no BOM, LF  x1" in r.stdout
    assert SECRET not in r.stdout and "CCO" not in r.stdout and "46.04" not in r.stdout


def test_unsafe_column_name_is_redacted(tmp_path):
    (tmp_path / "t.tsv").write_text("SMILES\tFormula\t" + SECRET + " Smith 12/3 (x)!\n")
    r = run(tmp_path)
    assert r.returncode == 0, r.stderr
    assert "[tab] smiles | formula | <other>" in r.stdout, r.stdout
    assert SECRET not in r.stdout and "Smith" not in r.stdout


def test_name_like_parameter_id_in_method_stream_is_not_printed(tmp_path):
    base = "MethodSubtree/Method1/DeviceMethod0/Period0/Experiment0/"
    cfb_write.write({"SampleSubtree/Sample1/Idx": bytes(86), base + "ExperimentHeader": exp_header(4),
                     base + "MassRangeEx/MassRangeEx": mass_range(["DP", "Caffeine", "Zorbalex"])}, tmp_path / "m.wiff")
    r = run(tmp_path)
    assert r.returncode == 0, r.stderr
    assert "scan type code 4: parameter id DP  x1" in r.stdout and "(<other>)" in r.stdout, r.stdout
    assert "Caffeine" not in r.stdout and SECRET not in r.stdout


def test_csv_header_columns_outside_the_vocabulary_are_counted_not_printed(tmp_path):
    (tmp_path / "o.csv").write_text("SMILES,Formula,Caffeine,Mass,Reaction\n")
    r = run(tmp_path)
    assert "smiles | formula | <other> | mass | reaction" in r.stdout and "Caffeine" not in r.stdout, r.stdout


def test_refuses_when_report_would_hold_a_file_name(tmp_path):
    # a folder named like a stream-shape word would be echoed by the report: the guard refuses the whole output
    d = tmp_path / "MassRangeEx"
    d.mkdir()
    make_wiff(d / "x.wiff")
    r = run(d)
    assert r.returncode == 3 and r.stdout == "" and "refused" in r.stderr, (r.returncode, r.stdout)


def test_usage_errors(tmp_path):
    assert run().returncode == 2
    assert run(tmp_path / "missing").returncode == 2
    assert run(tmp_path).returncode == 2  # empty folder: nothing found
