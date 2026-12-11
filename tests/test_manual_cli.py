"""The command reference pages of the manual are what tools/manual_cli.py writes from the command table of mzlab-cli, and the summary lists every one."""
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests"))
import cargo_util as cu  # noqa: E402
CLI = ROOT / "docs" / "manual" / "cli"


def test_the_reference_pages_are_current():
    # the release CLI (the prebuilt file in CI): without it manual_cli.py would `cargo run` a debug build of its own
    env = {**os.environ, "MZLAB_CLI": str(cu.cli_bin())}
    r = subprocess.run([sys.executable, str(ROOT / "tools/manual_cli.py"), "--check"], cwd=ROOT, capture_output=True, text=True, env=env)
    assert r.returncode == 0, r.stdout + r.stderr


def test_every_family_has_a_page_and_the_summary_lists_it():
    summary = (ROOT / "docs/manual/SUMMARY.md").read_text(encoding="utf-8")
    pages = sorted(CLI.glob("ref-*.md"))
    assert len(pages) >= 15
    for p in pages + [CLI / "reference.md"]:
        assert f"(cli/{p.name})" in summary, p.name


def test_the_hidden_interface_has_no_page():
    assert not (CLI / "ref-flow.md").exists() and not (CLI / "ref-llm.md").exists()
    assert "(reference.md)" in (CLI / "index.md").read_text(encoding="utf-8")
