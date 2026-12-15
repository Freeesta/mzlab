"""tools/ci_base.py: a pull request diffs against the first parent of the merge checkout (current main), never against the stale base of the event."""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import ci_base as cb  # noqa: E402


def git(cwd, *a):
    return subprocess.run(["git", "-C", str(cwd), "-c", "user.name=t", "-c", "user.email=t@t", *a], check=True, capture_output=True, encoding="utf-8").stdout.strip()


def commit(cwd, name):
    (cwd / name).write_text(name)
    git(cwd, "add", name)
    git(cwd, "commit", "-qm", name)
    return git(cwd, "rev-parse", "HEAD")


def merge_repo(tmp_path):
    """main moves after the PR branched; HEAD is the merge of the PR into the newer main, like refs/pull/N/merge."""
    git(tmp_path, "init", "-q", "-b", "main")
    old = commit(tmp_path, "a")
    git(tmp_path, "checkout", "-qb", "pr")
    commit(tmp_path, "mine")
    git(tmp_path, "checkout", "-q", "main")
    new = commit(tmp_path, "theirs")
    git(tmp_path, "merge", "-q", "--no-ff", "-m", "m", "pr")
    return old, new


def test_pull_request_uses_first_parent(tmp_path, monkeypatch):
    old, new = merge_repo(tmp_path)
    monkeypatch.chdir(tmp_path)
    assert cb.base("pull_request", old) == new
    changed = git(tmp_path, "diff", "--name-only", cb.base("pull_request", old), "HEAD").split()
    assert changed == ["mine"]
    assert sorted(git(tmp_path, "diff", "--name-only", old, "HEAD").split()) == ["mine", "theirs"]


def test_other_events_keep_the_fallback(tmp_path, monkeypatch):
    old, _ = merge_repo(tmp_path)
    monkeypatch.chdir(tmp_path)
    assert cb.base("push", "abc") == "abc"
    assert cb.base("merge_group", old) == old
    assert cb.base("", "") == ""


def test_not_a_merge_keeps_the_fallback(tmp_path, monkeypatch):
    git(tmp_path, "init", "-q", "-b", "main")
    commit(tmp_path, "a")
    commit(tmp_path, "b")
    monkeypatch.chdir(tmp_path)
    assert cb.base("pull_request", "abc") == "abc"


def fake_api(runs, compare_status="ahead"):
    """Records the paths asked and answers like the GitHub API."""
    asked = []

    def get(path):
        asked.append(path)
        if path.startswith("compare/"):
            return {"status": compare_status}
        return {"workflow_runs": runs}

    get.asked = asked
    return get


def test_push_uses_the_last_green_run_not_the_event_before():
    get = fake_api([{"head_sha": "rrr"}, {"head_sha": "ooo"}])
    assert cb.base("push", "before", "rust.yml", "sss", get) == "rrr"
    assert "status=success" in get.asked[0] and "event=push" in get.asked[0] and "branch=main" in get.asked[0]
    assert get.asked[1] == "compare/rrr...sss"


def test_push_skips_the_run_of_the_same_commit():
    assert cb.base("push", "before", "rust.yml", "sss", fake_api([{"head_sha": "sss"}, {"head_sha": "ooo"}])) == "ooo"


def test_push_doubt_runs_everything_never_the_event_before():
    assert cb.base("push", "before", "rust.yml", "sss", fake_api([])) == ""
    assert cb.base("push", "before", "rust.yml", "sss", fake_api([{"head_sha": "rrr"}], "diverged")) == ""
    assert cb.base("push", "before", "rust.yml", "sss", fake_api([{"head_sha": "rrr"}], "behind")) == ""

    def boom(path):
        raise OSError("api down")

    assert cb.base("push", "before", "rust.yml", "sss", boom) == ""


def test_without_a_workflow_a_push_keeps_the_fallback():
    assert cb.base("push", "before") == "before"
    assert cb.base("merge_group", "mg", "rust.yml", "sss", fake_api([{"head_sha": "rrr"}])) == "mg"
