"""tools/swh_save.py against recorded Software Heritage answers (no network): accepted, rejected, 429 then accepted, network down, dry run."""
import json
import sys
import urllib.error
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import swh_save as s  # noqa: E402

# shape of an anonymous "save code now" answer (invented id and date)
ACCEPTED = {"id": 4242, "origin_url": "https://github.com/mzCommons/mzlab", "visit_type": "git", "save_request_date": "2026-12-11T10:00:00+00:00",
            "save_request_status": "accepted", "save_task_status": "not yet scheduled", "visit_date": None, "note": None}


def replay(*answers):
    calls = []
    def send(url):
        calls.append(url)
        a = answers[len(calls) - 1]
        if isinstance(a, Exception):
            raise a
        return a
    return send, calls


def test_accepted_once():
    send, calls = replay((200, ACCEPTED))
    code, out = s.save(s.REPO, send=send, sleep=lambda _: None)
    assert code == 0 and calls == ["https://archive.softwareheritage.org/api/1/origin/save/git/url/https://github.com/mzCommons/mzlab/"]
    assert out == {"status": "accepted", "request_id": 4242, "task_status": "not yet scheduled", "url": calls[0], "http": 200}


def test_rejected_and_4xx_refused_without_retry():
    send, calls = replay((200, {**ACCEPTED, "save_request_status": "rejected"}))
    assert s.save(s.REPO, send=send, sleep=lambda _: None)[0] == 6 and len(calls) == 1
    send, calls = replay((403, {"reason": "origin not allowed"}))
    code, out = s.save(s.REPO, send=send, sleep=lambda _: None)
    assert code == 6 and len(calls) == 1 and out["reason"] == "origin not allowed"


def test_rate_limited_then_accepted_with_backoff():
    waits = []
    send, calls = replay((429, {}), (503, {}), (200, ACCEPTED))
    code, out = s.save(s.REPO, send=send, sleep=waits.append, log=lambda _: None)
    assert code == 0 and len(calls) == 3 and waits == [15.0, 30.0] and out["request_id"] == 4242


def test_network_down_is_exit_4():
    down = urllib.error.URLError("no route")
    send, calls = replay(down, down, down, down)
    code, out = s.save(s.REPO, send=send, sleep=lambda _: None, log=lambda _: None)
    assert code == 4 and len(calls) == 4 and out["status"] == "unreachable" and "no route" in out["reason"]


def test_dry_run_and_usage(capsys):
    assert s.main(["--dry-run", "--json"]) == 0
    out = json.loads(capsys.readouterr().out)
    assert out["status"] == "dry-run" and out["url"].endswith("/url/https://github.com/mzCommons/mzlab/")
    assert sorted(out) == ["http", "request_id", "status", "task_status", "url"]
    assert s.main(["--url", "http://x"]) == 1
