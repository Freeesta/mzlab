"""Test the max-size TIFF probe without launching Chromium or allocating the full raster."""
import base64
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


def test_tablet_page_embeds_build_inputs_and_requires_an_explicit_run(tmp_path):
    binding = tmp_path / (probe.MODULE + ".js")
    module = tmp_path / (probe.MODULE + "_bg.wasm")
    binding.write_bytes(b"// </script><script>bad()</script>")
    module.write_bytes(bytes(range(256)))
    html = tmp_path / "tablet.html"
    probe.tablet_html(tmp_path, html, 300)
    text = html.read_text(encoding="utf-8")
    for artifact in (binding, module):
        assert base64.b64encode(artifact.read_bytes()).decode("ascii") in text
        assert probe.digest(artifact) in text
    assert text.count("</script>") == 1
    assert "default-src 'none'" in text
    assert text.index("run.onclick") < text.index(probe.ENCODE)
    assert "[null, 4096, 4096, 300]" in text
    with pytest.raises(FileExistsError):
        probe.tablet_html(tmp_path, html, 300)
    assert html.read_text(encoding="utf-8") == text


def test_tablet_rejects_a_modified_download_before_decoding(tmp_path):
    path = tmp_path / "preview.tiff"
    path.write_bytes(b"wrong")
    with pytest.raises(AssertionError):
        probe.verify_max(path, 300, hashlib.sha256(b"right").hexdigest())
