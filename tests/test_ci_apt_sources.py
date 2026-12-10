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
