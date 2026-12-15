"""llms.txt (the summary for AI assistants, llmstxt.org layout) matches CITATION.cff, links only files that exist, and reaches the site root."""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import llms_txt  # noqa: E402


def test_the_file_on_disk_is_what_the_tool_writes():
    r = subprocess.run([sys.executable, str(ROOT / "tools" / "llms_txt.py"), "--check"], capture_output=True, text=True)
    assert r.returncode == 0, r.stderr


def test_the_layout_has_a_title_a_summary_and_links_to_files_that_exist():
    lines = llms_txt.render().splitlines()
    assert lines[0] == "# mzLab" and lines[2].startswith("> ")
    for _name, path, _note in llms_txt.LINKS:
        assert (ROOT / path).is_file(), path
    assert len(re.findall(r"\]\(https://github\.com/mzCommons/mzlab/blob/main/", llms_txt.render())) == len(llms_txt.LINKS)


def test_the_site_build_copies_it_to_the_root():
    assert '"llms.txt"' in (ROOT / "tools" / "build_site.py").read_text(encoding="utf-8")
