import json
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import claims_mcp as m


def rpc(method, **params):
    return m.handle({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})


def test_handshake_and_tool_list():
    assert rpc("initialize")["result"]["serverInfo"]["name"] == "mzlab-claims"
    assert m.handle({"jsonrpc": "2.0", "method": "notifications/initialized"}) is None
    names = [t["name"] for t in rpc("tools/list")["result"]["tools"]]
    assert names == ["claims_list", "claims_status", "claims_renew", "claims_note", "claims_handoff", "claims_accept"]
    for forbidden in ("reserve", "release", "prune"):
        assert not any(forbidden in n for n in names)  # coordinator-only actions stay on the CLI
    assert rpc("nope")["error"]["code"] == -32601


def test_missing_arguments_are_refused_without_running_anything(monkeypatch):
    monkeypatch.setattr(subprocess, "run", lambda *a, **k: pytest.fail("must not run"))
    assert m.call("claims_note", {"task": "T"}) == ("Missing argument: text", True)
    assert m.call("claims_handoff", {"task": "T", "owner": "A"})[1] is True
    assert m.call("claims_nothing", {})[1] is True


def test_command_line_is_built_from_the_schema(monkeypatch):
    seen = []
    done = lambda out="", err="", code=0: subprocess.CompletedProcess([], code, out, err)
    monkeypatch.setattr(subprocess, "run", lambda cmd, **k: seen.append(cmd) or done("[]"))
    assert m.call("claims_list", {}) == ("[]", False)
    m.call("claims_note", {"task": "T", "text": "- starts with a dash", "owner": "Claude"})
    m.call("claims_accept", {"task": "T", "owner": "Claude", "branch": "claude/x"})
    m.call("claims_renew", {"task": "T", "owner": "ignored"})
    tail = lambda c: c[c.index("--"):]
    assert seen[0][-3:] == ["--json", "--", "list"] or tail(seen[0]) == ["--", "list"]
    assert tail(seen[1]) == ["--", "note", "T", "- starts with a dash"] and "--owner" in seen[1]
    assert "--branch" in seen[2] and tail(seen[2]) == ["--", "accept", "T"]
    assert "--owner" not in seen[3] and tail(seen[3]) == ["--", "renew", "T"]


def test_cli_errors_come_back_as_tool_errors(monkeypatch):
    monkeypatch.setattr(subprocess, "run", lambda *a, **k: subprocess.CompletedProcess([], 2, "", "Unknown task\n"))
    assert m.call("claims_renew", {"task": "T"}) == ("Unknown task", True)


def test_server_speaks_only_json_rpc_on_stdout():
    lines = [{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}, {"jsonrpc": "2.0", "method": "notifications/initialized"},
             {"jsonrpc": "2.0", "id": 2, "method": "tools/list"}]
    run = subprocess.run([sys.executable, str(Path(m.__file__))], input="".join(json.dumps(x) + "\n" for x in lines) + "garbage\n",
                         capture_output=True, text=True, timeout=30)
    out = [json.loads(x) for x in run.stdout.splitlines()]
    assert [o["id"] for o in out] == [1, 2]


def test_heartbeat_needs_no_task_and_bad_requests_do_not_kill_the_server(monkeypatch):
    seen = []
    monkeypatch.setattr(subprocess, "run", lambda cmd, **k: seen.append(cmd) or subprocess.CompletedProcess([], 0, "ok", ""))
    assert m.call("claims_renew", {}) == ("ok", False) and seen[0][-2:] == ["--", "renew"]
    for params in ({"name": "claims_note", "arguments": ["x"]}, {"name": {"a": 1}}, ["x"]):
        reply = m.handle({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params})
        assert reply["error"]["code"] == -32602


def test_timeout_is_a_tool_error_that_names_the_unknown_outcome(monkeypatch):
    def boom(*a, **k):
        raise subprocess.TimeoutExpired("git", 120)
    monkeypatch.setattr(subprocess, "run", boom)
    text, bad = m.call("claims_accept", {"task": "T", "owner": "Claude"})
    assert bad and "Outcome unknown" in text and "claims_list" in text


def test_nul_byte_in_an_argument_is_a_tool_error():
    text, bad = m.call("claims_note", {"task": "T", "text": "a\x00b"})
    assert bad and "NUL" in text
