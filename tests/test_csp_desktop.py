"""The CSP of the desktop window (tauri.conf.json) is the one of the page (index.html) plus the three extra sources of prepare.py."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXTRA = " mzlab: http://mzlab.localhost ipc: http://ipc.localhost"


def test_desktop_csp_equals_the_page_csp():
    html = (ROOT / "mzlab/web/index.html").read_text(encoding="utf-8")
    page = re.search(r'Content-Security-Policy" content="([^"]+)"', html).group(1)
    conf = json.loads((ROOT / "crates/mzlab-desktop/tauri.conf.json").read_text(encoding="utf-8"))
    sec = conf["app"]["security"]
    assert sec["csp"] == page.replace("connect-src 'self'", "connect-src 'self'" + EXTRA, 1)
    assert "'unsafe-eval'" not in sec["csp"]
    # without this Tauri adds nonces and the inline scripts of the page stop running
    assert sec["dangerousDisableAssetCspModification"] is True


def test_no_blob_scripts_in_the_page_or_the_window():
    """A page-controlled `blob:` URL must never run as script (SEC-APP-ORIGIN); workers keep `blob:` under worker-src."""
    html = (ROOT / "mzlab/web/index.html").read_text(encoding="utf-8")
    page = re.search(r'Content-Security-Policy" content="([^"]+)"', html).group(1)
    conf = json.loads((ROOT / "crates/mzlab-desktop/tauri.conf.json").read_text(encoding="utf-8"))["app"]["security"]["csp"]
    for csp in (page, conf):
        script = next(d for d in csp.split(";") if d.strip().startswith("script-src"))
        assert "blob:" not in script and "data:" not in script
    for root in ("mzlab/web", "TP_Mine", "flow"):
        for f in (ROOT / root).rglob("*.js"):
            if "vendor" in f.parts:
                continue
            assert not re.search(r"import\(\s*URL\.createObjectURL", f.read_text(encoding="utf-8")), f"{f}: a module imported from a blob: URL"
