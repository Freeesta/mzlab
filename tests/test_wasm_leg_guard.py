"""Guard of the wasm legs of the suite: the skip condition lives only in tests/cargo_util.py (`wasm_leg`), and with the tools hidden a wasm test file fails in CI and skips on a machine without them."""
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

TESTS = Path(__file__).resolve().parent
COPY = re.compile(r'\(\s*"cargo",\s*"wasm-bindgen"|shutil\.which\(\s*"wasm-bindgen"\s*\)')


def test_no_file_keeps_its_own_copy_of_the_wasm_skip_condition():
    copies = [p.name for p in sorted(TESTS.glob("*.py")) if p.name not in ("cargo_util.py", Path(__file__).name) and COPY.search(p.read_text(encoding="utf-8"))]
    assert not copies, f"use cargo_util.wasm_leg instead of a copy of the condition in: {copies}"


def _canary(ci):
    env = {k: v for k, v in os.environ.items() if k not in ("CI", "GITHUB_ACTIONS", "PYTEST_ADDOPTS")}
    env["PATH"] = tempfile.mkdtemp(prefix="mzlab-nopath-")   # an empty folder: cargo, wasm-bindgen and node are hidden
    if ci:
        env["GITHUB_ACTIONS"] = "true"
    return subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "-p", "no:xdist", "-rs", str(TESTS / "test_xic_wasm.py")], env=env, capture_output=True, text=True, cwd=TESTS.parent).stdout


def test_without_the_tools_a_wasm_file_fails_in_ci():
    out = _canary(True)
    assert "test_the_tools_are_there_in_ci" in out and "failed" in out and "skipped" not in out, out[-1500:]


def test_without_the_tools_a_wasm_file_skips_outside_ci():
    out = _canary(False)
    assert "failed" not in out and "skipped" in out, out[-1500:]
