"""tools/controlla_fondi.py in a temporary repository: a merge of main without a conflict is refused, one with a conflict is not."""
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import controlla_fondi as c  # noqa: E402


def sh(cwd, *a):
    return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def commit(repo, name, text, msg):
    (Path(repo) / name).write_text(text)
    sh(repo, "add", "-A")
    sh(repo, "commit", "-qm", msg)


def clone_with_main_ahead(tmp_path, same_file):
    """A branch claude/x one commit ahead of the base, and main one commit ahead of it, on the same file or on another one."""
    origin, clone = tmp_path / "o.git", tmp_path / "c"
    sh(tmp_path, "init", "-q", "--bare", "-b", "main", str(origin))
    sh(tmp_path, "clone", "-q", str(origin), str(clone))
    commit(clone, "a.txt", "base\n", "base")
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "-b", "claude/x")
    commit(clone, "a.txt", "branch\n", "branch")
    sh(clone, "checkout", "-q", "main")
    commit(clone, "a.txt" if same_file else "b.txt", "main\n", "main")
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "claude/x")
    sh(clone, "fetch", "-q", "origin")
    return clone


def merge_main(clone):
    subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "merge", "--no-edit", "origin/main"], cwd=clone, capture_output=True, text=True)
    return sh(clone, "rev-parse", "HEAD")


def test_a_merge_without_conflict_is_refused(tmp_path):
    clone = clone_with_main_ahead(tmp_path, same_file=False)
    head = merge_main(clone)
    assert c.unneeded(clone, "", head) == [head]


def test_a_merge_that_resolved_a_conflict_passes(tmp_path):
    clone = clone_with_main_ahead(tmp_path, same_file=True)
    merge_main(clone)                                   # stops on the conflict
    (clone / "a.txt").write_text("resolved\n")
    sh(clone, "add", "-A")
    sh(clone, "commit", "-qm", "merge")
    head = sh(clone, "rev-parse", "HEAD")
    assert c.unneeded(clone, "", head) == []


def test_a_plain_push_and_an_already_pushed_merge_pass(tmp_path):
    clone = clone_with_main_ahead(tmp_path, same_file=False)
    before = sh(clone, "rev-parse", "HEAD")
    assert c.unneeded(clone, "", before) == []
    head = merge_main(clone)
    assert c.unneeded(clone, head, head) == []          # the remote already holds it


def test_the_override_lets_it_through(tmp_path, monkeypatch):
    clone = clone_with_main_ahead(tmp_path, same_file=False)
    head = merge_main(clone)
    monkeypatch.setattr(c, "unneeded", lambda *a: [head])
    monkeypatch.setenv("MZLAB_MAIN_MERGE_OK", "1")
    monkeypatch.setattr(c.Path, "resolve", lambda self: clone / "tools" / "x.py")
    assert c.main(["", head]) == 0
    monkeypatch.delenv("MZLAB_MAIN_MERGE_OK")
    assert c.main(["", head]) == 1
