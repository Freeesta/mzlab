"""Regressions of the site bug hunt of 2026-12-07 (molecules archive, blocked localStorage, `$&` in names)."""
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent


@pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")
def test_site_fixes():
    r = subprocess.run(["node", str(ROOT / "tests" / "site_fixes_node.mjs")], capture_output=True, text=True, check=False)
    assert r.returncode == 0, (r.stdout + r.stderr)[-2000:]
