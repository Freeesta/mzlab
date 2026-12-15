"""tools/ci_apt_sources.py: the pure parts (apt policy reading, release name, the source it writes)."""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tools"))
import ci_apt_sources as m


def test_candidate_is_read_from_the_policy():
    assert m.has_candidate("fonts-unifont:\n  Installed: (none)\n  Candidate: 1:16.0.02-1\n  Version table:\n")
    assert not m.has_candidate("fonts-unifont:\n  Installed: (none)\n  Candidate: (none)\n")
    assert not m.has_candidate("")


def test_release_name_comes_from_os_release():
    assert m.codename('NAME="Ubuntu"\nVERSION_CODENAME=resolute\nID=ubuntu\n') == "resolute"
    assert m.codename('VERSION_CODENAME="noble"\n') == "noble"
    assert m.codename("ID=ubuntu\n") == ""


def test_source_lists_updates_security_and_universe():
    text = m.sources_text("resolute")
    assert "Suites: resolute resolute-updates resolute-security\n" in text
    assert "universe" in text and text.startswith("Types: deb\n")
    assert "Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg" in text


class Done:
    def __init__(self, code):
        self.returncode = code


def test_other_mirror_replaces_the_runner_mirror_only():
    old = "URIs: mirror+file:/etc/apt/apt-mirrors.txt\nSuites: resolute\n"
    assert m.other_mirror(old) == "URIs: http://archive.ubuntu.com/ubuntu/\nSuites: resolute\n"
    assert m.other_mirror("deb http://azure.archive.ubuntu.com/ubuntu resolute main") == "deb http://archive.ubuntu.com/ubuntu resolute main"
    assert m.other_mirror("URIs: https://packages.microsoft.com/ubuntu/26.04/prod\n") == "URIs: https://packages.microsoft.com/ubuntu/26.04/prod\n"


def test_deps_run_under_a_time_limit_that_stops_apt_too():
    cmd = m.deps_command("chromium", 240)
    assert cmd[:6] == ["sudo", "timeout", "-k", "10", "240", "env"] and cmd[-2:] == ["install-deps", "chromium"]


def test_a_healthy_mirror_installs_once_then_the_browser():
    calls = []
    moved = []

    def run(cmd):
        calls.append(cmd)
        return Done(0)

    assert m.install_playwright("chromium", run, lambda: moved.append(1)) == 0
    assert not moved and len(calls) == 2 and calls[1][-2:] == ["install", "chromium"]


def test_a_slow_mirror_is_replaced_once_and_retried():
    calls = []
    moved = []
    codes = iter([124, 0, 0])

    def run(cmd):
        calls.append(cmd)
        return Done(next(codes))

    assert m.install_playwright("chromium", run, lambda: moved.append(1)) == 0
    assert moved == [1] and len(calls) == 3
    assert calls[0][4] == str(m.DEPS_LIMIT) and calls[1][4] == str(m.DEPS_LIMIT_LAST)


def test_a_real_failure_is_not_retried_and_keeps_its_code():
    calls = []

    def run(cmd):
        calls.append(cmd)
        return Done(100)

    assert m.install_playwright("chromium", run, lambda: calls.append("moved")) == 100
    assert len(calls) == 1


def test_a_second_timeout_fails():
    codes = iter([124, 124])
    assert m.install_playwright("chromium", lambda cmd: Done(next(codes)), lambda: None) == 124


def test_outside_linux_the_browser_is_still_installed(monkeypatch):
    calls = []
    monkeypatch.setattr(m.sys, "platform", "darwin")
    monkeypatch.setattr(m.sys, "argv", ["ci_apt_sources.py", "--playwright", "webkit"])
    monkeypatch.setattr(m.subprocess, "run", lambda cmd, **kw: calls.append(cmd) or Done(0))
    assert m.main() == 0
    assert calls == [[m.sys.executable, "-m", "playwright", "install", "--with-deps", "webkit"]]


def test_outside_linux_without_a_browser_does_nothing(monkeypatch):
    monkeypatch.setattr(m.sys, "platform", "win32")
    monkeypatch.setattr(m.sys, "argv", ["ci_apt_sources.py"])
    assert m.main() == 0


def test_the_mirror_switch_finishes_dpkg_and_bounds_the_refresh(monkeypatch):
    calls = []
    monkeypatch.setattr(m.glob, "glob", lambda pattern: [])
    monkeypatch.setattr(m, "sh", lambda *cmd: calls.append(cmd))
    m.switch_mirror()
    assert calls[0][:5] == ("sudo", "timeout", "-k", "10", "120") and "dpkg" in calls[0]
    assert calls[1][:5] == ("sudo", "timeout", "-k", "10", "120") and "update" in calls[1]
