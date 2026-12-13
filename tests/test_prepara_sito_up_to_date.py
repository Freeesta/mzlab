"""prepara_sito.up_to_date() must see a newer script in every folder build_site.py copies into the site (mzlab/web, TP_Mine, flow), or the e2e run on a stale site."""
import os, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import prepara_sito as ps  # noqa: E402


def _tree(root: Path) -> Path:
    st = root / "site" / "static"
    for rel in ("wasm/mzlab_wasm_bg.wasm", "wasm-lib/mzlab_lib_wasm.js", "wasm-lettori/manifest.json", "wasm-feat/flowcal/mzlab_flowcal_wasm_bg.wasm"):
        (st / rel).parent.mkdir(parents=True, exist_ok=True); (st / rel).write_text("x")
    (root / "site" / "index.html").write_text("x")
    for d in ("mzlab/web", "TP_Mine/js", "flow/js", "crates"): (root / d).mkdir(parents=True)
    (root / "Cargo.lock").write_text("x")
    wasm = st / "wasm" / "mzlab_wasm_bg.wasm"
    wasm.touch()
    return wasm


def test_a_newer_script_in_any_copied_folder_makes_the_site_stale(tmp_path, monkeypatch):
    monkeypatch.setattr(ps, "ROOT", tmp_path)
    wasm = _tree(tmp_path); old = time.time() - 100
    for f in tmp_path.rglob("*"):
        if f.is_file(): os.utime(f, (old, old))
    assert ps.up_to_date()
    for rel in ("mzlab/web/a.js", "TP_Mine/js/b.js", "flow/js/c.js"):
        f = tmp_path / rel; f.write_text("y")      # newer than the .wasm
        assert not ps.up_to_date(), rel
        os.utime(f, (old, old)); assert ps.up_to_date(), rel
    assert wasm.exists()


def test_calibration_route_required_on_the_browser_site(tmp_path, monkeypatch):
    monkeypatch.setattr(ps, "ROOT", tmp_path)
    _tree(tmp_path)
    assert ps.up_to_date()
    assert "flowcal" in ps.ROUTES
    (tmp_path / "site/static/wasm-feat/flowcal/mzlab_flowcal_wasm_bg.wasm").unlink()
    assert not ps.up_to_date()
