"""P7: pre-push hook installer, refusal of a bad push, warning at 90% of the cap for hot files."""
import os
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import controlla  # noqa: E402
import installa_hook as ih  # noqa: E402


def git(cwd, *a):
    return subprocess.run(["git", *a], cwd=cwd, capture_output=True, text=True)


def repo(tmp_path):
    git(tmp_path, "init", "-q")
    git(tmp_path, "config", "user.email", "t@example.org")
    git(tmp_path, "config", "user.name", "t")
    return tmp_path


@pytest.mark.skipif(sys.platform == "win32", reason="Windows has no executable bit")
def test_installs_removes_and_respects_foreign_hook(tmp_path):
    r = repo(tmp_path)
    assert "installed" in ih.install(r)
    h = r / ".git" / "hooks" / "pre-push"
    assert h.is_file() and h.stat().st_mode & 0o111 and "pre_pr.py --fast" in h.read_text()
    assert "removed" in ih.togli(r) and not h.exists()
    h.write_text("#!/bin/sh\necho mine\n")
    assert "left alone" in ih.install(r) and h.read_text().endswith("mine\n")
    assert "no hook" in ih.togli(r)


def test_hook_refuses_when_checks_fail_and_ignores_deletions(tmp_path):
    r = repo(tmp_path)
    (r / "tools").mkdir()
    (r / "tools" / "pre_pr.py").write_text("import sys; sys.exit(1)\n")
    hook = ROOT / "tools" / "hook_pre_push.sh"
    refs = "refs/heads/x abc123 refs/heads/x 0000\n"
    assert subprocess.run(["sh", str(hook)], cwd=r, input=refs, text=True, capture_output=True).returncode == 1
    dele = "(delete) 0000000000000000000000000000000000000000 refs/heads/x abc\n"
    assert subprocess.run(["sh", str(hook)], cwd=r, input=dele, text=True, capture_output=True).returncode == 0


def test_hook_hides_the_worktree_git_dir_from_the_checks(tmp_path):
    """GIT-BARE-FLIP: git gives a hook run from a worktree GIT_DIR; a `git init` below it must not re-initialise the worktree (core.bare = true)."""
    main, wt = tmp_path / "main", tmp_path / "wt"
    main.mkdir()
    repo(main)
    git(main, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "a")
    assert git(main, "worktree", "add", "-q", str(wt), "-b", "w").returncode == 0
    (wt / "tools").mkdir()
    (wt / "tools" / "pre_pr.py").write_text("import subprocess, tempfile; subprocess.run(['git', 'init', '-q', tempfile.mkdtemp()], check=True)\n")
    env = {k: v for k, v in os.environ.items() if k not in ("CLAUDE_CODE_REMOTE", "MZLAB_CLOUD")}
    env["GIT_DIR"] = git(wt, "rev-parse", "--absolute-git-dir").stdout.strip()
    refs = "refs/heads/w abc123 refs/heads/w def456\n"
    done = subprocess.run(["sh", str(ROOT / "tools" / "hook_pre_push.sh")], cwd=wt, input=refs, text=True, capture_output=True, env=env)
    assert done.returncode == 0, done.stderr
    assert git(main, "config", "core.bare").stdout.strip() == "false"


def test_hot_files_warn_from_90_percent(tmp_path, monkeypatch):
    monkeypatch.setattr(controlla.indice, "ROOT", tmp_path)
    (tmp_path / "a.js").write_text("x\n" * 455)
    (tmp_path / "b.js").write_text("x\n" * 300)
    (tmp_path / "c.js").write_text("x\n" * 460)
    doc = tmp_path / "docs" / "agenti"
    doc.mkdir(parents=True)
    (doc / "d.md").write_text("y" * 24000)
    tocchi = {"a.js": 6, "b.js": 9, "c.js": 5, "docs/agenti/d.md": 7, "gone.js": 8}
    out = controlla.hot_neighbors(tocchi)
    assert len(out) == 2 and any(o.startswith("a.js has 456 lines") for o in out)
    assert any(o.startswith("docs/agenti/d.md is 23.4 KB") for o in out)


def test_hot_counts_first_parent_commits(tmp_path, monkeypatch):
    r = repo(tmp_path)
    for i in range(3):
        (r / "f.txt").write_text(str(i))
        if i == 2:
            (r / "g.txt").write_text("g")
        git(r, "add", ".")
        git(r, "commit", "-qm", f"c{i}")
    monkeypatch.setattr(controlla.indice, "ROOT", r)
    assert controlla.caldi("HEAD") == {"f.txt": 3, "g.txt": 1}
    assert controlla.caldi("no-such-ref") == {}
