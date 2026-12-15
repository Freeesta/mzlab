"""The commit a CI job diffs against, for changed-file detection.
`python3 tools/ci_base.py <fallback sha>` prints it. On `pull_request` the checkout is the merge of the PR into the CURRENT main, so the PR's own files are
the diff of that merge commit with its first parent (main); the event's `base.sha` is where the PR branched and, once main moved, counts other people's files
as the PR's. A push to main with CI_BASE_WORKFLOW set (rust.yml, sito-rust.yml) diffs against the newest commit where a push run of that workflow succeeded, not against
`event.before`: the runs of main replace each other in the queue, and a cancelled run's Rust change would be lost to a docs-only push behind it. Any doubt there (no such
run, an API error, a commit that is not an ancestor) prints nothing, so the caller runs everything. Any other event (merge_group), or a checkout that is not a merge
(needs fetch-depth 2), prints the fallback unchanged."""
import os
import subprocess
import sys
import urllib.parse
from typing import Callable

import ci_same_commit


def first_parent() -> str:
    """HEAD^1 when HEAD is a merge commit, else an empty string."""
    try:
        if subprocess.run(["git", "rev-parse", "--verify", "-q", "HEAD^2"], capture_output=True).returncode != 0:
            return ""
        return subprocess.run(["git", "rev-parse", "HEAD^1"], check=True, capture_output=True, encoding="utf-8").stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return ""


def last_verified(workflow: str, sha: str, get: Callable[[str], dict] | None = None) -> str:
    """Head of the newest completed push run of WORKFLOW on main that succeeded (a success covers every change up to its commit, by induction), when it is an
    ancestor of SHA; an empty string on any doubt. A run that was cancelled or red does not move the base."""
    get = get or ci_same_commit.api
    try:
        q = urllib.parse.urlencode({"branch": "main", "event": "push", "status": "success", "per_page": 10})
        for run in get(f"actions/workflows/{workflow}/runs?{q}").get("workflow_runs", []):
            head = run.get("head_sha") or ""
            if not head or head == sha:
                continue
            status = get(f"compare/{head}...{sha}").get("status")
            print(f"last green push run of {workflow}: {head[:12]} ({status})", file=sys.stderr)
            return head if status == "ahead" else ""
    except Exception as e:  # noqa: BLE001 - any API failure means "run everything"
        print(f"no verified base ({e}): running everything", file=sys.stderr)
        return ""
    print(f"no green push run of {workflow} on main: running everything", file=sys.stderr)
    return ""


def base(event: str, fallback: str, workflow: str = "", sha: str = "", get: Callable[[str], dict] | None = None) -> str:
    if event == "push" and workflow and sha:
        return last_verified(workflow, sha, get)
    return (first_parent() if event == "pull_request" else "") or fallback


if __name__ == "__main__":
    main_push = os.environ.get("GITHUB_REF") == "refs/heads/main"
    print(base(os.environ.get("GITHUB_EVENT_NAME", ""), sys.argv[1] if len(sys.argv) > 1 else "",
               os.environ.get("CI_BASE_WORKFLOW", "") if main_push else "", os.environ.get("GITHUB_SHA", "")))
