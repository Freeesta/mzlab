"""tools/ci_attesa.py: the pre-push warning shows only while the replaced commit's CI is still going with nothing red."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import ci_attesa as c  # noqa: E402


def run(i, name, status, conclusion=None):
    return {"id": i, "name": name, "status": status, "conclusion": conclusion}


def test_running_nothing_red_warns():
    v = c.verdict([run(1, "quick tests", "completed", "success"), run(2, "pytest (3.11)", "queued")])
    assert v == {"wait": True, "open": 1, "red": []}


def test_red_job_lets_the_fix_through():
    assert not c.verdict([run(1, "javascript", "completed", "failure"), run(2, "browser", "in_progress")])["wait"]


def test_all_done_no_warning():
    assert not c.verdict([run(1, "a", "completed", "success"), run(2, "b", "completed", "skipped")])["wait"]
    assert not c.verdict([])["wait"]


def test_rerun_replaces_the_red():
    v = c.verdict([run(1, "rust-ok", "completed", "failure"), run(5, "rust-ok", "in_progress")])
    assert v["wait"] and v["red"] == []


def test_new_branch_and_offline_are_silent(capsys, monkeypatch):
    assert c.main(["0" * 40, "--json"]) == 0
    assert '"wait": false' in capsys.readouterr().out
    monkeypatch.setattr(c, "runs_of", lambda sha: (_ for _ in ()).throw(OSError("offline")))
    assert c.main(["abc", "--json"]) == 0
    out = capsys.readouterr()
    assert '"unknown": true' in out.out and out.err == ""


def test_hook_passes_the_remote_sha():
    hook = (Path(__file__).resolve().parent.parent / "tools" / "hook_pre_push.sh").read_text()
    assert 'tools/ci_attesa.py "$remote"' in hook and hook.rstrip().endswith("exec python3 tools/pre_pr.py --fast")
