"""Cloud mail, using isolated Git repositories and no network."""
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import agent_mail as mail


@pytest.fixture()
def clones(tmp_path, monkeypatch):
    remote = tmp_path / "remote"
    subprocess.run(["git", "init", "-q", "--bare", str(remote)], check=True)
    paths = []
    for name in ("codex/a", "claude/b", "codex/c"):
        path = tmp_path / name
        path.mkdir(parents=True)
        monkeypatch.setattr(mail, "ROOT", path)
        mail.git("init", "-q", "-b", name)
        mail.git("config", "user.name", "Test")
        mail.git("config", "user.email", "test@example.org")
        mail.git("remote", "add", "origin", str(remote))
        mail.git("commit", "--allow-empty", "-qm", "Work")
        paths.append(path)
    return paths


def test_exchange(clones, monkeypatch):
    a, b, c = clones
    monkeypatch.setattr(mail, "ROOT", a)
    before = mail.git("rev-parse", "HEAD")
    assert not mail.exchange("codex")
    event = ("codex", "ready", "codex-123-1", 123, "a" * 40)
    assert mail.exchange(*event) == "sent"
    assert mail.exchange(*event) == "unchanged"
    assert mail.exchange("codex", "status", event[2]) == "pending"
    with pytest.raises(ValueError, match="already"):
        mail.exchange("codex", "blocked", event[2], 123)
    with pytest.raises(ValueError, match="prefix"):
        mail.exchange("claude", "ack", event[2])
    monkeypatch.setattr(mail, "ROOT", b)
    assert mail.exchange("claude")[event[2]][1:] == ["ready", 123, "a" * 40]
    assert mail.exchange("claude", "ack", event[2]) == "sent"
    assert mail.exchange("claude", "ack", event[2]) == "unchanged"
    assert not mail.exchange("claude")
    assert mail.exchange("claude", "review", "claude-234-1", 234) == "sent"
    monkeypatch.setattr(mail, "ROOT", c)
    assert mail.exchange("codex", "status", event[2]) == "acknowledged"
    assert list(mail.exchange("codex")) == ["claude-234-1"]
    monkeypatch.setattr(mail, "ROOT", a)
    assert mail.git("rev-parse", "HEAD") == before
    assert not mail.git("status", "--porcelain")
    assert {line.split()[1] for line in mail.git("ls-remote", "--heads", "origin").splitlines()} == set(mail.REFS.values())


def test_retry_stale_writer(clones, monkeypatch):
    a, b, c = clones
    publish = mail.publish

    def race(role, head, box):
        monkeypatch.setattr(mail, "publish", publish)
        monkeypatch.setattr(mail, "ROOT", c)
        mail.exchange("codex", "blocked", "codex-12-1", 12)
        monkeypatch.setattr(mail, "ROOT", a)
        return publish(role, head, box)

    monkeypatch.setattr(mail, "ROOT", a)
    monkeypatch.setattr(mail, "publish", race)
    assert mail.exchange("codex", "ready", "codex-11-1", 11) == "sent"
    monkeypatch.setattr(mail, "ROOT", b)
    assert set(mail.exchange("claude")) == {"codex-11-1", "codex-12-1"}


def test_limits_and_origin(clones, monkeypatch):
    with pytest.raises(ValueError, match="origin"):
        mail.check_origin()
    monkeypatch.setattr(mail, "LIMIT", 1)
    with pytest.raises(ValueError, match="mismatched"):
        mail.exchange("codex", "ready", "codex-1-1", 2)
    with pytest.raises(ValueError, match="SHA"):
        mail.exchange("codex", "ready", "codex-1-1", 1, "private text")
    mail.exchange("codex", "ready", "codex-1-1", 1)
    with pytest.raises(ValueError, match="full"):
        mail.exchange("codex", "ready", "codex-2-1", 2)
    monkeypatch.setattr(mail, "MAX_BYTES", 1)
    with pytest.raises(ValueError, match="object"):
        mail.exchange("codex")


def test_foreign_tree_is_preserved(clones):
    mail.git("push", "-q", "origin", "HEAD:" + mail.REFS["codex"])
    with pytest.raises(ValueError, match="tree"):
        mail.exchange("codex", "ready", "codex-1-1", 1)
    assert mail.git("ls-remote", "origin", mail.REFS["codex"]).split()[0] == mail.git("rev-parse", "HEAD")
