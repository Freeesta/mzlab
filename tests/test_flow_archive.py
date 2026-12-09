"""`mzlab-cli flow archive` read by Python alone: the ZIP of a synthetic run opens with `zipfile`, every line of MANIFEST.sha256 matches its file, every
mzML is an indexedmzML whose offsets, indexListOffset and SHA-1 fileChecksum are right, the tables are there as CSV and mzTab-M, and the same run folder
gives the same bytes. Synthetic data only (tools/dati_sintetici.py)."""
import hashlib
import json
import re
import subprocess
import sys
import zipfile
from pathlib import Path

import numpy as np

from cargo_util import build, cli_argv

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import dati_sintetici as ds  # noqa: E402

NAMES = ["s-t0.mzML", "s-t30.mzML"]
PLAN = {"format": "mzflow/2", "inputs": [{"name": n, "type": "raw"} for n in NAMES], "steps": [
    {"id": "idx", "step": "index.mzidx@1", "in": {"source": [f"file:{n}" for n in NAMES]}},
    {"id": "det", "step": "features.detect@1", "in": {"index": ["idx.index"]}},
    {"id": "ali", "step": "features.align@1", "in": {"peaks": ["det.peaks"]}},
    {"id": "gap", "step": "features.gapfill@1", "in": {"table": "ali.table", "index": ["idx.index"]}}]}


def cli(*a, code=0):
    r = subprocess.run(cli_argv(*a), cwd=ROOT, capture_output=True)
    assert r.returncode == code, (a, r.returncode, r.stderr[-2000:])
    return r.stdout.decode()


def check_index(name, b):
    """The offsets of an indexedmzML point at their elements, indexListOffset at <indexList>, the checksum covers the bytes up to <fileChecksum>."""
    assert b.lstrip().startswith(b"<?xml") and b"<indexedmzML " in b[:2000], name
    at = int(re.search(rb"<indexListOffset>(\d+)</indexListOffset>", b).group(1))
    assert b[at:at + 11] == b"<indexList ", name
    n = 0
    for kind, block in re.findall(rb'<index name="(spectrum|chromatogram)">(.*?)</index>', b[at:], re.S):
        for ref, off in re.findall(rb'<offset idRef="([^"]*)">(\d+)</offset>', block):
            tag = b[int(off):int(off) + 2000]
            assert tag.startswith(b"<" + kind + b" "), (name, ref, off)
            assert re.search(rb'\sid="' + re.escape(ref) + b'"', tag.split(b">", 1)[0]), (name, ref)
            n += 1
    assert n > 0, name
    end = b.index(b"<fileChecksum>") + len(b"<fileChecksum>")
    said = re.search(rb"<fileChecksum>([0-9a-f]{40})</fileChecksum>", b).group(1).decode()
    assert hashlib.sha1(b[:end]).hexdigest() == said, name
    return n


def test_the_archive_reads_without_mzlab(tmp_path):
    build("-p", "mzlab-cli")
    data = tmp_path / "data"
    data.mkdir()
    for n, t in zip(NAMES, [0, 30]):
        ds.full_scan(data / n, t, np.random.default_rng(7 + t))
    (tmp_path / "plan.json").write_text(json.dumps(PLAN))
    run = tmp_path / "run"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(data), "--out", str(run))
    zf = tmp_path / "a.zip"
    doc = json.loads(cli("flow", "archive", str(run), "--in", str(data), "--out", str(zf), "--json"))
    assert doc["schema"] == "archive/1" and doc["left_out"] == [{"path": "run/cache", "reason": "run.folder", "detail": doc["left_out"][0]["detail"]}]
    first = zf.read_bytes()
    assert hashlib.sha256(first).hexdigest() == doc["sha256"] and len(first) == doc["bytes"]

    z = zipfile.ZipFile(zf)
    assert z.testzip() is None
    names = z.namelist()
    assert names[:2] == ["README.txt", "MANIFEST.sha256"] and names == [f["path"] for f in doc["files"]]
    lines = z.read("MANIFEST.sha256").decode().splitlines()
    assert len(lines) == len(names) - 1
    for line in lines:
        sha, path = line.split("  ", 1)
        assert hashlib.sha256(z.read(path)).hexdigest() == sha, path
    mzml = [n for n in names if n.lower().endswith(".mzml")]
    assert mzml == [f"inputs/{n}" for n in NAMES]
    for n in mzml:
        assert check_index(n, z.read(n)) == 1111 + 3
    for t in ["tables/gap.csv", "tables/gap.mzTab", "tables/ali.csv", "run/plan.json", "run/prov.json", "schemas/archive-1.json", "schemas/prov-1.json"]:
        assert t in names, t
    assert b"\nMTD\tmzTab-version\t2.0.0-M\n" in z.read("tables/gap.mzTab")
    readme = z.read("README.txt").decode()
    assert "sha256sum -c MANIFEST.sha256" in readme and all(n in readme for n in names[2:])
    json.loads(z.read("schemas/archive-1.json"))
    z.close()  # Windows cannot replace a file that is still open (os error 32)

    cli("flow", "archive", str(run), "--in", str(data), "--out", str(zf), code=6)
    cli("flow", "archive", str(run), "--in", str(data), "--out", str(zf), "--force")
    assert zf.read_bytes() == first


def test_a_gzip_mzml_input_comes_out_indexed(tmp_path):
    """An `.mzML.gz` input (a plain mzML gzipped) is unzipped and given an index: its offsets and checksum are right."""
    import gzip
    build("-p", "mzlab-cli")
    data = tmp_path / "data"
    data.mkdir()
    for n, t in zip(NAMES, [0, 30]):
        ds.full_scan(data / n, t, np.random.default_rng(7 + t))
    gz = data / (NAMES[1] + ".gz")
    gz.write_bytes(gzip.compress((data / NAMES[1]).read_bytes()))
    (data / NAMES[1]).unlink()
    names = [NAMES[0], gz.name]
    plan = {**PLAN, "inputs": [{"name": n, "type": "raw"} for n in names]}
    plan["steps"] = [dict(PLAN["steps"][0], **{"in": {"source": [f"file:{n}" for n in names]}})]
    (tmp_path / "plan.json").write_text(json.dumps(plan))
    run = tmp_path / "run"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(data), "--out", str(run))
    zf = tmp_path / "a.zip"
    doc = json.loads(cli("flow", "archive", str(run), "--in", str(data), "--out", str(zf), "--json"))
    row = next(f for f in doc["files"] if f["path"] == "inputs/" + NAMES[1])
    assert row["kind"] == "input" and row["from"] == gz.name and row["note"].startswith("unzipped from gzip"), row
    z = zipfile.ZipFile(zf)
    assert check_index(row["path"], z.read(row["path"])) == 1111 + 3
