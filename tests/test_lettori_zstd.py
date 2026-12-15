"""The module `zstd` (the zstd decoder alone, crates/mzlab-lettori-wasm) with the module `aperti`: an mzML with zstd arrays is written with the values of the file, `aperti` alone stops
with `error.zstdModule` (never a file with empty spectra). Same Node harness as tests/test_lettori_parita.py (it skips without the wasm32 target and wasm-bindgen)."""
import base64
import json
import math
import re
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_lettori_parita import ROOT, b64, da_wasm, package, run, tools  # noqa: E402,F401  (`tools` is the fixture)


def zstd_raw(b: bytes) -> bytes:
    """A valid zstd frame of one raw (stored) block: what the decoder reads, with no compressor needed here (b < 65,792 bytes)."""
    n = len(b)
    head = b"\x28\xb5\x2f\xfd" + (bytes([0x20, n]) if n < 256 else b"\x60" + struct.pack("<H", n - 256))
    return head + struct.pack("<I", 1 | (n << 3))[:3] + b


def mzml_zstd(path: Path, n=6, pts=40, zstd=True, mixed=False):
    """n MS1 scans whose m/z (64-bit) and intensity (32-bit) arrays are plain zstd (MS:1003780), as a zstd mzML of any writer; `zstd=False`: the same values with no compression."""
    def arr(vals, fmt, acc, name, kind, kname, zstd=zstd):
        z = b"".join(struct.pack(fmt, v) for v in vals)
        if zstd:
            z = zstd_raw(z)
        comp = ("MS:1003780", "zstd compression") if zstd else ("MS:1000576", "no compression")
        return ('<binaryDataArray encodedLength="%d"><cvParam cvRef="MS" accession="%s" name="%s" value=""/><cvParam cvRef="MS" accession="%s" name="%s" value=""/>'
                '<cvParam cvRef="MS" accession="%s" name="%s" value=""/><binary>%s</binary></binaryDataArray>' % (len(b64(z)), acc, name, comp[0], comp[1], kind, kname, b64(z)))
    t = ('<?xml version="1.0" encoding="utf-8"?>\n<mzML xmlns="http://psi.hupo.org/ms/mzml" version="1.1.0"><cvList count="1"><cv id="MS" fullName="Proteomics Standards Initiative Mass Spectrometry Ontology" version="4.1.0" URI="x"/></cvList>'
         '<run id="r" defaultInstrumentConfigurationRef="IC"><spectrumList count="%d">' % n)
    for k in range(n):
        mz = [100 + 0.37 * i + 0.001 * (i % 7) for i in range(pts)]
        it = [float(1000 * (1 + math.sin(i + k)) ** 2 + 50) for i in range(pts)]
        t += ('<spectrum index="%d" id="scan=%d" defaultArrayLength="%d"><cvParam cvRef="MS" accession="MS:1000511" name="ms level" value="1"/><cvParam cvRef="MS" accession="MS:1000127" name="centroid spectrum" value=""/>'
              '<cvParam cvRef="MS" accession="MS:1000130" name="positive scan" value=""/><scanList count="1"><cvParam cvRef="MS" accession="MS:1000795" name="no combination" value=""/><scan><cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="%.1f" unitCvRef="UO" unitAccession="UO:0000010" unitName="second"/></scan></scanList>'
              '<binaryDataArrayList count="2">%s%s</binaryDataArrayList></spectrum>' % (k, k + 1, pts, 3.0 * k,
              arr(mz, "<d", "MS:1000523", "64-bit float", "MS:1000514", "m/z array", zstd and not (mixed and k % 2)), arr(it, "<f", "MS:1000521", "32-bit float", "MS:1000515", "intensity array", zstd and not (mixed and k % 2))))
    t += "</spectrumList></run></mzML>\n"
    path.write_text(t, encoding="utf-8")
    return path


def test_a_zstd_mzml_is_read_by_aperti_with_the_module_zstd_with_the_values_of_the_file_and_alone_it_asks_for_it(tools):
    """The decoder lives in the module `zstd` only, a few KB (lettori-worker.js loads it for such a file and `aperti` calls it): the mzML written holds the values of the arrays, with no compression term,
    and `aperti` stops on the same file with the mark that sends the page there. (The CLI refuses to convert an mzML, so the values of the file are the reference.)"""
    ds = mzml_zstd(tools["tmp"] / "run.mzML", n=3, pts=40)
    piano0 = tools["tmp"] / "piano_zstd.json"
    out0 = tools["tmp"] / "wasm_zstd.mzML"
    piano0.write_text(json.dumps({"members": [{"name": "run.mzML", "path": str(ds)}], "out": str(out0)}))
    r0 = run(["node", str(ROOT / "tests/lettori_parita_node.js"), str(package(tools, "aperti")), str(piano0), str(package(tools, "zstd"))])
    assert r0.returncode == 0, r0.stderr[-800:]
    wasm = out0.read_bytes().decode()
    assert "MS:1003780" not in wasm and wasm.count("<spectrum ") == 3 and "MS:1000574" in wasm
    raw = [zlib.decompress(base64.b64decode(t)) for t in re.findall(r"<binary>([^<]+)</binary>", wasm)]   # the writer packs the arrays with zlib, the types of the file kept
    arrays = [struct.unpack("<40d", r) for r in raw if len(r) == 320] + [struct.unpack("<40f", r) for r in raw if len(r) == 160]
    for k in range(3):
        mz = [100 + 0.37 * i + 0.001 * (i % 7) for i in range(40)]
        it = [struct.unpack("<f", struct.pack("<f", 1000 * (1 + math.sin(i + k)) ** 2 + 50))[0] for i in range(40)]
        assert tuple(mz) in arrays and tuple(it) in arrays, k
    piano = tools["tmp"] / "piano_aperti_zstd.json"
    piano.write_text(json.dumps({"members": [{"name": "run.mzML", "path": str(ds)}], "out": str(tools["tmp"] / "x.mzML")}))
    r = run(["node", str(ROOT / "tests/lettori_parita_node.js"), str(package(tools, "aperti")), str(piano)])
    assert r.returncode == 1 and "error.zstdModule" in r.stderr, r.stderr[-800:]


def test_a_mixed_zstd_mzml_is_not_written_with_empty_spectra_when_the_module_zstd_is_missing(tools):
    """A spectrum that needs the decoder stops the read (it is not a damaged spectrum left out), so `aperti` alone never writes a file with the zstd spectra empty; with the module `zstd` all three have their points."""
    (tools["tmp"] / "mixed").mkdir(exist_ok=True)
    ds = mzml_zstd(tools["tmp"] / "mixed" / "run.mzML", n=3, pts=40, mixed=True)
    piano = tools["tmp"] / "piano_mixed.json"
    piano.write_text(json.dumps({"members": [{"name": "run.mzML", "path": str(ds)}], "out": str(tools["tmp"] / "mixed.mzML")}))
    node = ["node", str(ROOT / "tests/lettori_parita_node.js"), str(package(tools, "aperti")), str(piano)]
    alone = run(node)
    assert alone.returncode == 1 and "error.zstdModule" in alone.stderr, alone.stderr[-800:]
    both = run(node + [str(package(tools, "zstd"))])
    assert both.returncode == 0, both.stderr[-800:]
    out = (tools["tmp"] / "mixed.mzML").read_text()
    assert out.count("<spectrum ") == 3 and "warn.file.damaged" not in out and all(len(zlib.decompress(base64.b64decode(t))) in (320, 160) for t in re.findall(r"<binary>([^<]+)</binary>", out))
