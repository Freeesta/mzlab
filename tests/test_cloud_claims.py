"""Two independent clones compete for a task without a shared filesystem."""
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import cloud_claims as c


def test_two_clones_cannot_both_start(tmp_path, monkeypatch):
    remote = tmp_path / "remote"
    subprocess.run(["git", "init", "--bare", "-q", str(remote)], check=True)
    a, b = tmp_path / "a", tmp_path / "b"
    for path in a, b:
        path.mkdir()
        monkeypatch.setattr(c, "ROOT", path)
        c.git("init", "-q")
        c.git("config", "user.name", "Test")
        c.git("config", "user.email", "test@example.org")
        c.git("remote", "add", "origin", str(remote))
    claims = {}
    c.reserve(claims, "X", "work", "Claude", ["src"], 4, {})
    c.publish(None, claims)
    head, stale = c.read()
    stale["X"]["checkout"] = c.checkout_id()
    monkeypatch.setattr(c, "ROOT", a)
    base, first = c.read()
    first["X"]["checkout"] = c.checkout_id()
    c.publish(base, first)
    monkeypatch.setattr(c, "ROOT", b)
    with pytest.raises(subprocess.CalledProcessError):
        c.publish(head, stale)
    _, latest = c.read()
    assert latest == first
    with pytest.raises(SystemExit):
        c.check(latest, "work", ["src/a"], c.checkout_id())


def test_exclusive_paths_and_expiry():
    claims = {}
    c.reserve(claims, "X", "x", "Claude", ["src/file"], 1, {})
    claims["X"]["checkout"] = "one"
    c.check(claims, "x", ["src/file"], "one")
    for path in ["src", "src/file", "src/file/sub"]:
        with pytest.raises(SystemExit):
            c.reserve(claims, "Y", "y", "Codex", [path], 1, {})
    with pytest.raises(SystemExit):
        c.reserve(claims, "Y", "y", "Codex", ["lib"], 1, {12: {"lib/a"}})
    c.reserve(claims, "Y", "y", "Codex", ["src/file2"], 1, {})
    with pytest.raises(SystemExit):
        c.check(claims, "x", ["other"], "one")
    with pytest.raises(SystemExit):
        c.check(claims, "other", ["src/file"], "two")
    claims["X"]["expires"] = 0
    with pytest.raises(SystemExit):
        c.check(claims, "x", ["src/file"], "one")


def test_coordinator_has_a_slot(monkeypatch):
    monkeypatch.delenv("MZLAB_COORDINATOR", raising=False)
    claims = {}
    c.reserve(claims, "a", "a", "Codex", ["a"], 1, {})
    c.reserve(claims, "a2", "a2", "Codex", ["a2"], 1, {})  # several tasks per owner
    c.reserve(claims, "b", "b", "Copilot", ["b"], 1, {})
    with pytest.raises(SystemExit):
        c.reserve(claims, "c", "c", "Antigravity", ["c"], 1, {})  # no fourth agent
    c.reserve(claims, "d", "d", "Claude", ["d"], 1, {})  # coordinator keeps its slot
    claims["b"]["expires"] = 0  # an expired lease frees the slot
    c.reserve(claims, "c", "c", "Antigravity", ["c"], 1, {})


def test_coordinator_is_configurable(monkeypatch):
    monkeypatch.setenv("MZLAB_COORDINATOR", "Codex")
    claims = {}
    for task in ("a", "b"):
        c.reserve(claims, task, task, "W" + task, [task], 1, {})
    c.reserve(claims, "c", "c", "Codex", ["c"], 1, {})
    with pytest.raises(SystemExit):
        c.reserve(claims, "d", "d", "Claude", ["d"], 1, {})


def test_mixed_push_checks_non_deleted_branch(monkeypatch):
    monkeypatch.setenv("MZLAB_CLOUD", "1")
    hook = Path(__file__).resolve().parents[1] / "tools/hook_pre_push.sh"
    zero = "0" * 40
    ref = f"(delete) {zero} refs/heads/old {zero}\nHEAD {zero[:-1]}1 refs/heads/wrong {zero}\n"
    r = subprocess.run(["sh", str(hook)], input=ref, text=True, capture_output=True, cwd=hook.parent)
    assert r.returncode != 0 and "assigned branch" in r.stderr
