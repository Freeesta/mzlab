"""The page side of quitting with a job running (mzlab/web/quit-jobs.js), run in node with a fake Tauri."""
import json
import subprocess
from pathlib import Path

MJS = Path(__file__).with_name("quit_jobs_node.mjs")


def test_keep_working_does_nothing_and_quit_closes_the_window_after_the_engine_is_told():
    out = json.loads(subprocess.run(["node", str(MJS)], check=True, capture_output=True, encoding="utf-8").stdout)
    assert out["keep"] == [[], ["2 conversions"]], "Keep working: nothing is sent, the window stays"
    assert out["quit"] == [["quit_jobs_ok", "close"], ["2 conversions", "1 flow run"]], "Quit: the engine lets the exit through, then the window closes"
    assert out["once"] == 3, "one question at a time: the second event while the box is open is not asked"
