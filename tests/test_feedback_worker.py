"""The Worker of the no-account report form (tools/feedback-worker/): runs `node --test` on it (size, content type, keys, rate limits, daily cap, defanged
@/#/links, no GitHub error echoed) and checks that the site posts exactly the keys and limits the Worker takes. Skipped without node outside CI."""
import re
import shutil
import subprocess
from pathlib import Path

import pytest
from cargo_util import CI

ROOT = Path(__file__).resolve().parent.parent
W = ROOT / "tools" / "feedback-worker"


def test_worker_node_suite():
    if not shutil.which("node"):
        if CI:
            pytest.fail("node missing in CI")
        pytest.skip("node not available")
    p = subprocess.run(["node", "--test", "--test-reporter=tap", "test/"], cwd=W, capture_output=True, text=True, timeout=120)
    out = p.stdout + p.stderr
    assert p.returncode == 0 and "# fail 0" in out and "# skipped 0" in out, out[-3000:]


def test_site_and_worker_agree_on_limits():
    site = (ROOT / "mzlab" / "web" / "bug-report-testo.js").read_text(encoding="utf-8")
    worker = (W / "worker.js").read_text(encoding="utf-8")
    site_max = int(re.search(r"FEEDBACK_MAX = (\d+)", site).group(1))
    assert f"MAX_BODY = {site_max}" in worker
    assert "kind: tp.label, title:" in (ROOT / "mzlab" / "web" / "bug-report.js").read_text(encoding="utf-8")


def test_rate_binding_declared():
    toml = (W / "wrangler.toml").read_text(encoding="utf-8")
    for line in ('name = "RATE"', "simple = { limit = 3, period = 60 }", 'name = "RATE_ALL"', "simple = { limit = 10, period = 60 }",
                 'name = "CAP"', 'class_name = "DailyCap"', 'new_sqlite_classes = ["DailyCap"]'):
        assert line in toml, line
    assert "[[unsafe.bindings]]" not in toml, "the rate limit binding is GA: [[ratelimits]]"
    assert "GITHUB_TOKEN" not in re.sub(r"(?m)^#.*$", "", toml), "the token is a secret, never in wrangler.toml"
