"""tools/tolerance_sweep.py: the outcome of a case and the changes it applies, on synthetic files (no library needed)."""
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import tolerance_sweep as ts  # noqa: E402


def test_outcomes():
    clean = {"a": "1", "b": "2"}
    assert ts.classify(0, "", clean, dict(clean))["outcome"] == "same"
    assert ts.classify(0, "", clean, {"a": "1", "b": "9"})["outcome"] == "silent"
    assert ts.classify(0, "", clean, {"a": "1"})["outcome"] == "silent"
    assert ts.classify(3, "warn.file.damaged", clean, {"a": "1"})["outcome"] == "partial"
    assert ts.classify(1, "err.file.rawVersion", clean, None) == {"outcome": "refused", "key": "err.file.rawVersion"}
    assert ts.classify(0, "", None, None)["outcome"] == "opens"


def test_error_key_is_the_first_catalogue_key():
    assert ts.error_key("error: x.raw: err.file.rawVersion version=67\nwarn.file.damaged") == "err.file.rawVersion"
    assert ts.error_key("done") == ""


def test_changes_touch_only_the_copy(tmp_path):
    raw = tmp_path / "x.raw"
    raw.write_bytes(bytes(100))
    ts.apply(tmp_path, ("u32", "*.raw", 36, 67))
    assert struct.unpack("<I", raw.read_bytes()[36:40])[0] == 67
    ts.apply(tmp_path, ("junk", "*.raw", 0.5, 8))
    assert raw.read_bytes()[50:58] == b"\xab" * 8
    scan = tmp_path / "x.wiff.scan"
    block = bytes([0xFE, 0xFF, 0xFF, 0xFF]) + struct.pack("<I", 2)
    scan.write_bytes(block * 3)
    ts.apply(tmp_path, ("wiffver", 0))
    assert scan.read_bytes().count(struct.pack("<I", 4)) == 3


def test_mzml_terms(tmp_path):
    m = tmp_path / "x.mzML"
    m.write_text(("<spectrum >" + ts.ZLIB) * 12, encoding="utf-8")
    ts.apply(tmp_path, ("mzmlterm", 10))
    assert m.read_text(encoding="utf-8").count("MS:1009999") == 1
    ts.apply(tmp_path, ("mzmlterm", -1))
    assert "MS:1000574" not in m.read_text(encoding="utf-8")


def test_items_ignore_shifting_attributes(tmp_path):
    a, b = tmp_path / "a.mzML", tmp_path / "b.mzML"
    a.write_text('<spectrum index="0" id="s1" defaultArrayLength="3"><p/></spectrum>')
    b.write_text('<spectrum index="7" id="s1" defaultArrayLength="3"><p/></spectrum>')
    assert ts.items(a) == ts.items(b) == {"s1": "<p/>"}
