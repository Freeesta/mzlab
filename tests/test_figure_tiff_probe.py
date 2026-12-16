"""Test the max-size TIFF probe without launching Chromium or allocating the full raster."""
import hashlib
import importlib.util
import json
from pathlib import Path

import pytest

spec = importlib.util.spec_from_file_location(
    "tiff_probe", Path(__file__).resolve().parents[1] / "tools/figure_tiff_browser_probe.py"
)
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)


def test_coordinates_survive_tile_boundaries_and_zero_alpha():
    assert probe.MAX_EDGE == 4096
    for y in (0, 1, 255, 256, 4095):
        row = probe.rgba_row(y)
        assert len(row) == 4096 * 4
        for x in (0, 1, 255, 256, 4095):
            r, g, b, a = row[x * 4:x * 4 + 4]
            assert r + (b & 15) * 256 == x
            assert g + (b >> 4) * 256 == y
            assert a == (x + y) % 256


def test_digest_covers_the_final_partial_chunk(tmp_path):
    path = tmp_path / "export.tiff"
    data = bytes(65536) + b"end"
    path.write_bytes(data)
    assert probe.digest(path) == hashlib.sha256(data).hexdigest()


def test_cli_summary_must_match_real_output(tmp_path, monkeypatch):
    dst = tmp_path / "out.tiff"
    dst.write_bytes(b"fixture")
    report = dict(schema="figure-export/1", format="tiff", width=4096, height=4096, dpi=300, bytes=7)
    monkeypatch.setattr(probe.subprocess, "check_output", lambda cmd: json.dumps(report))
    args = ("cli", tmp_path / "input", dst, 4096, 4096, 300)
    probe.cli_export(*args)
    for field in ("width", "height", "dpi", "bytes"):
        report[field] += 1
        with pytest.raises(AssertionError):
            probe.cli_export(*args)
        report[field] -= 1
