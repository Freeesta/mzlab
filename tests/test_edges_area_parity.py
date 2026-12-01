"""The `edges` baseline has one definition, in Rust (`manint::edges_measure`): `mzlab-cli peak area --baseline edges` and the engine .wasm (`peak_area`, mode 3, what the Data view
asks) give the same bytes on a Gaussian of height 1000 on an offset of +50 and of -50 (window 1.1-1.5 min, 0.01 min steps), the negative one measured with the line held at 0
(3311.93, height 950: the Data view's number; the unclamped formula gave 4511.93, height 1000), and so does the end mean the page places handles on (peak_area with a == b on one sample); picchi.js holds none of that arithmetic. Skipped without cargo,
wasm-bindgen or node on a machine; in CI it fails."""
import json
import math
import os
import shutil
from pathlib import Path

import pytest
from cargo_util import build, cli, run

ROOT = Path(__file__).resolve().parents[1]
TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
# skipped on a machine without the tools, but never silently in CI: there it must run
needs_tools = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("edges") / "pkg"
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    return d


def trace(offset):
    rt = [i * 0.01 for i in range(300)]
    return rt, [1000.0 * math.exp(-(((t - 1.3) / 0.03) ** 2) / 2) + offset for t in rt]


@needs_tools
@pytest.mark.parametrize("offset", [50.0, -50.0])
def test_site_app_and_cli_give_the_same_edges_bytes(pkg, tmp_path, offset):
    rt, y = trace(offset)
    (tmp_path / "t.tsv").write_text("\n".join(f"{a!r}\t{b!r}" for a, b in zip(rt, y)), encoding="utf-8")
    (tmp_path / "t.json").write_text(json.dumps({"rt": rt, "y": y}), encoding="utf-8")
    app = cli("peak", "area", str(tmp_path / "t.tsv"), "--from", "1.1", "--to", "1.5", "--baseline", "edges").stdout.strip()
    site = json.loads(run("node", str(ROOT / "tests" / "edges_area_node.js"), str(pkg), str(tmp_path / "t.json"), "1.1", "1.5").stdout)
    assert site["wasm"] == app
    got = json.loads(app)
    assert got["baseline"] == "edges" and "below" not in got
    if offset < 0:
        assert got["area"] == pytest.approx(3311.93, abs=0.5) and got["height"] == pytest.approx(950.0, abs=1e-6)
        assert got["line"][1] == 0.0 and got["line"][3] == 0.0
    else:
        assert got["area"] == pytest.approx(4511.93, abs=0.5) and got["height"] == pytest.approx(1000.0, abs=1.0)
    # the end means the page puts handles and dots on are the engine's line
    assert site["ends"] == pytest.approx([got["line"][1], got["line"][3]], abs=1e-9)


def test_the_page_holds_no_baseline_arithmetic():
    """integ() and edge3 are gone: no mean of three points, no trapezoid sum minus a line in the page's baseline code."""
    web = ROOT / "mzlab" / "web"
    src = (web / "picchi.js").read_text(encoding="utf-8")
    assert "edge3" not in src and "function integ(" not in src and "baseAt" not in src
    for f in ("integra-base.js", "integra-estremi.js", "integra-segue.js", "integra-valli.js", "grafici.js"):
        text = (web / f).read_text(encoding="utf-8")
        assert "edge3" not in text and "integ(s" not in text, f
