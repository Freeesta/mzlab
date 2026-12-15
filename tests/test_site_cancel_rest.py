"""SITE-CANCEL-REST: cancelled conversions leave no partial mzML, one Flow pool, a balanced memory raise, a replaced Flow session stops its jobs."""
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent


@pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")
def test_site_cancel_leftovers():
    r = subprocess.run(["node", str(ROOT / "tests" / "site_cancel_rest_node.mjs")], capture_output=True, text=True, check=False, cwd=ROOT)
    assert r.returncode == 0, (r.stdout + r.stderr)[-2500:]
