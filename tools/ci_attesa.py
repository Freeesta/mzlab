#!/usr/bin/env python3
"""Warns before a push when the CI of the commit it replaces is still queued or running with nothing red.

A new push cancels that run: its runner minutes are lost and the PR waits in the queue again (runners are shared, AGENTS.md).
Called by tools/hook_pre_push.sh with the remote SHA; it only warns (stderr), never refuses, and stays silent when GitHub
cannot be reached in a few seconds. Standard library only.

    python3 tools/ci_attesa.py REMOTE_SHA [--json]
Exit 0 always (1 on a usage error).
"""
from __future__ import annotations

import json
import sys
import urllib.request

API = "https://api.github.com/repos/mzCommons/mzlab"
RED = {"failure", "timed_out", "startup_failure", "action_required"}


def runs_of(sha: str, timeout: float = 5.0) -> list[dict]:
    req = urllib.request.Request(f"{API}/commits/{sha}/check-runs?per_page=100",
                                 headers={"Accept": "application/vnd.github+json", "User-Agent": "mzlab-ci-attesa"})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.load(r).get("check_runs", [])


def verdict(runs: list[dict]) -> dict:
    """{"wait": bool, "open": n, "red": [names]}: wait is true when some check is still queued or running and none is red."""
    latest: dict[str, dict] = {}
    for r in sorted(runs, key=lambda r: r.get("id", 0)):       # a re-run of a job replaces the earlier one
        latest[r.get("name", "")] = r
    open_ = [n for n, r in latest.items() if r.get("status") != "completed"]
    red = sorted(n for n, r in latest.items() if r.get("status") == "completed" and r.get("conclusion") in RED)
    return {"wait": bool(open_) and not red, "open": len(open_), "red": red}


def message(v: dict) -> str:
    return (f"WARNING: the CI of the commit this push replaces is still going ({v['open']} checks queued or running, none red).\n"
            "This push cancels that run and puts the PR at the back of the queue. Group the fixes and push once the run ends,\n"
            "unless the push fixes a red (AGENTS.md, runners are shared).")


def main(argv: list[str]) -> int:
    args = [a for a in argv if not a.startswith("--")]
    if len(args) != 1:
        print("usage: ci_attesa.py REMOTE_SHA [--json]", file=sys.stderr)
        return 1
    sha = args[0]
    if set(sha) == {"0"}:                                       # a new branch: no run to cancel
        v = {"wait": False, "open": 0, "red": []}
    else:
        try:
            v = verdict(runs_of(sha))
        except Exception:                                       # offline or slow: the push is not held up
            v = {"wait": False, "open": 0, "red": [], "unknown": True}
    if "--json" in argv:
        print(json.dumps(v, sort_keys=True))
    if v["wait"]:
        print(message(v), file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
