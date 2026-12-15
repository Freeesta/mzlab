"""The editor frame (Ketcher) carries its own policy on the site, the same one the desktop window sends for it (`FRAME_CSP`, update_serve.rs): a script
injected through a drawing file cannot be inline, cannot load from another host and cannot send data out (SEC-DRAW-FRAME-ORIGIN, hardening step)."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRAME = ROOT / "mzlab/web/vendor/ketcher/index.html"
SERVE = ROOT / "crates/mzlab-desktop/src/update_serve.rs"


def meta_csp() -> str:
    m = re.search(r'<meta http-equiv="Content-Security-Policy" content="([^"]+)"', FRAME.read_text(encoding="utf-8"))
    assert m, "the editor frame has no Content-Security-Policy meta"
    return m.group(1)


def test_frame_policy_is_the_one_of_the_desktop_window():
    m = re.search(r'const FRAME_CSP: &str = "([^"]+)";', SERVE.read_text(encoding="utf-8"))
    assert m and m.group(1) == meta_csp()


def test_frame_policy_blocks_inline_script_and_outside_hosts():
    csp = dict(d.strip().split(" ", 1) for d in meta_csp().split(";"))
    assert "'unsafe-inline'" not in csp["script-src"]
    for k in ("default-src", "script-src", "worker-src", "connect-src", "img-src", "font-src"):
        assert not re.search(r"https?:|\*", csp[k]), k
    assert csp["object-src"] == "'none'" and csp["base-uri"] == "'none'"
