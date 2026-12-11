"""Deploy step of pages.yml: a re-run of an old pages run must not publish an older site over a newer one. `--deploy-decision` writes `stale=true` to
$GITHUB_OUTPUT when a NEWER pages run on main has already finished green (it published, or deferred to one that did), else `stale=false`.
A newer run that is only queued or running does NOT count: with a push every ~20 min and a run of ~25 min that rule left every run skipping its deploy and no site was published for hours (10 Dec 2026).
The site itself is tried before the deploy by the `smoke` job of pages.yml.
Usage: ci_cancello.py --deploy-decision; reads GITHUB_TOKEN, GITHUB_REPOSITORY, GITHUB_RUN_ID, GITHUB_API_URL (job needs `actions: read`)."""
import json
import os
import sys
import urllib.request
from typing import Callable


def api(path: str) -> dict:
    base = os.environ.get("GITHUB_API_URL", "https://api.github.com")
    req = urllib.request.Request(f"{base}/repos/{os.environ['GITHUB_REPOSITORY']}/{path}",
                                 headers={"Authorization": f"Bearer {os.environ['GITHUB_TOKEN']}", "Accept": "application/vnd.github+json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def superseded(run_id: int, runs: list[dict]) -> str | None:
    """The id of a NEWER pages.yml run on main that has finished green (the newer site is out); queued, running, failed, cancelled and skipped ones do not count."""
    for r in runs:
        if r["id"] > run_id and r.get("conclusion") == "success":
            return str(r["id"])
    return None


def pages_runs() -> list[dict]:
    return api("actions/workflows/pages.yml/runs?branch=main&event=push&per_page=30")["workflow_runs"]


def deploy_decision(run_id: int, runs: Callable[[], list[dict]] = pages_runs) -> str:
    """'stale=true' when a newer pages run already published, else 'stale=false'. An API error means deploy: the smoke round already passed for this
    commit, and a commit that changes no site files starts no pages run, so refusing on a doubt would strand the site."""
    try:
        newer = superseded(run_id, runs())
    except OSError as e:
        print(f"API error, deploying: {e}", flush=True)
        newer = None
    print(f"newer pages run: {newer or 'none'}", flush=True)
    return f"stale={'true' if newer else 'false'}"


if __name__ == "__main__":
    if sys.argv[1:] != ["--deploy-decision"]:
        sys.exit(__doc__)
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
        f.write(deploy_decision(int(os.environ["GITHUB_RUN_ID"])) + "\n")
