"""tools/release_auto.py: the nightly release verdict on recorded facts, the switch words, and a bump of a copy of the real version files."""
import datetime as dt
import json
import re
import shutil
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import release_auto as ra  # noqa: E402
import versione  # noqa: E402

NOW = "2026-12-15T01:00:00Z"


def facts(**over):
    f = {
        "now": NOW, "switch_file": "on\n", "switch_var": "", "main_sha": "a" * 40,
        "main_runs": {"test.yml": "success", "rust.yml": "success"},
        "night": {"conclusion": "success", "created_at": "2026-12-14T02:17:00Z", "url": "u", "sha": "b" * 40},
        "last_release_at": "2026-12-13T01:40:00Z", "open_pr": None,
        "changelog": {"version": "4.5.7", "previous": "v4.5.6", "prs": [{"number": 1}, {"number": 2}]},
    }
    f.update(over)
    return f


def test_green_night_and_new_prs_give_a_release():
    v = ra.decide(facts())
    assert v["release"] and v["version"] == "4.5.7" and v["prs"] == 2


@pytest.mark.parametrize("over, words", [
    ({"switch_file": "off\n"}, "switched off by docs/release/AUTO"),
    ({"switch_var": "off"}, "variable MZLAB_RELEASE_AUTO"),
    ({"switch_file": "pause-until 2026-12-15\n"}, "paused"),
    ({"switch_file": "maybe\n"}, "expected on, off"),
    ({"open_pr": 77}, "#77 is still open"),
    ({"last_release_at": "2026-12-14T20:00:00Z"}, "less than 20 h"),
    ({"main_runs": {"test.yml": "success"}}, "rust.yml: no run"),
    ({"main_runs": {"test.yml": "failure", "rust.yml": "in_progress"}}, "test.yml: failure; rust.yml: in_progress"),
    ({"night": None}, "no finished scheduled"),
    ({"night": {"conclusion": "failure", "created_at": "2026-12-14T02:17:00Z", "url": "u"}}, "is failure"),
    ({"night": {"conclusion": "success", "created_at": "2026-12-13T02:17:00Z", "url": "u"}}, "h old"),
    ({"changelog": None}, "no PR merged"),
    ({"changelog": {"version": "4.6.0", "previous": "v4.5.6", "prs": [{}]}}, "owner's yes"),
])
def test_every_stop_says_why(over, words):
    v = ra.decide(facts(**over))
    assert not v["release"] and words in v["reason"]


def test_a_minor_goes_once_its_checklist_is_on_main():
    v = ra.decide(facts(changelog={"version": "4.6.0", "previous": "v4.5.6", "prs": [{}]}, checklist_ready=True))
    assert v["release"] and v["version"] == "4.6.0"


def test_a_pause_ends_the_day_after():
    assert ra.switch_state("pause-until 2026-12-13\n# comment\n", "", dt.date(2026, 12, 13))[0] is False
    assert ra.switch_state("pause-until 2026-12-13\n", "", dt.date(2026, 12, 14)) == (True, "on")
    assert ra.switch_state("", "", dt.date(2026, 12, 14)) == (True, "on")


def test_the_committed_switch_is_valid():
    text = (ROOT / "docs/release/AUTO").read_text(encoding="utf-8")
    assert "expected on, off" not in ra.switch_state(text, "", dt.date(2030, 1, 1))[1]


def test_exit_codes_from_recorded_facts(tmp_path, capsys):
    p = tmp_path / "f.json"
    p.write_text(json.dumps(facts()), encoding="utf-8")
    assert ra.main(["--facts", str(p), "--json"]) == 0
    assert json.loads(capsys.readouterr().out)["version"] == "4.5.7"
    p.write_text(json.dumps(facts(changelog=None)), encoding="utf-8")
    assert ra.main(["--facts", str(p)]) == 3


def test_bump_rewrites_every_version_file_once(tmp_path):
    files = [f for f, _ in ra.PATTERNS] + [".zenodo.json", "Cargo.lock"]
    for f in set(files):
        (tmp_path / f).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / f, tmp_path / f)
    old = versione.versioni(tmp_path)["Cargo.toml"]
    lock_before = (tmp_path / "Cargo.lock").read_text(encoding="utf-8")
    changed = ra.bump(tmp_path, old, "9.9.9", "2030-01-02")
    assert "Cargo.lock" in changed and "mzlab/web/lr.js" in changed
    assert versione.controlla(tmp_path, "v9.9.9") == []
    for f, _ in ra.PATTERNS:
        assert "9.9.9" in (tmp_path / f).read_text(encoding="utf-8"), f
    assert 'window.MZLAB_BUILD = "9.9.9+dev"' in (tmp_path / "mzlab/web/version.js").read_text(encoding="utf-8")
    assert 'date-released: "2030-01-02"' in (tmp_path / "CITATION.cff").read_text(encoding="utf-8")
    lock = (tmp_path / "Cargo.lock").read_text(encoding="utf-8")
    # only workspace crates move: every registry crate keeps its bytes
    assert lock.count('version = "9.9.9"') == len(re.findall(ra.LOCK.format(v=re.escape(old)), lock_before)) > 10
    assert 'source = "registry' in lock and lock.count("source = ") == lock_before.count("source = ")
    with pytest.raises(ValueError):
        ra.bump(tmp_path, old, "9.9.10", "2030-01-02")  # the old version is gone: no silent half bump
