"""Lets a nightly job reuse what the push run of the same commit already did, instead of doing it again.
`artifact WORKFLOW JOB NAME SHA`: writes `run_id=<id>` to $GITHUB_OUTPUT when a push run of WORKFLOW on SHA has JOB green and still holds the artifact NAME
(notte.yml `sito` then downloads the .wasm that sito-rust.yml built for that commit). `done WORKFLOW JOB SHA`: writes `done=true` when a push run of WORKFLOW
on SHA has JOB green (sito-rust.yml skips its nightly repeat). Any doubt (no such run, an API error, a job skipped or red) writes nothing: the job does its work."""
import json
import os
import sys
import urllib.parse
import urllib.request
from typing import Callable

Api = Callable[[str], dict]


def api(path: str) -> dict:
    base = os.environ.get("GITHUB_API_URL", "https://api.github.com")
    req = urllib.request.Request(f"{base}/repos/{os.environ['GITHUB_REPOSITORY']}/{path}",
                                 headers={"Authorization": f"Bearer {os.environ['GITHUB_TOKEN']}", "Accept": "application/vnd.github+json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def green_runs(workflow: str, job: str, sha: str, get: Api) -> list[int]:
    """Ids of the completed push runs of WORKFLOW on SHA whose job JOB succeeded, newest first (a skipped job means the run's filter did not build)."""
    q = urllib.parse.urlencode({"head_sha": sha, "event": "push", "status": "completed", "per_page": 10})
    out = []
    for run in get(f"actions/workflows/{workflow}/runs?{q}").get("workflow_runs", []):
        if run.get("head_sha") != sha:
            continue
        jobs = get(f"actions/runs/{run['id']}/jobs?per_page=100").get("jobs", [])
        if any(j.get("name") == job and j.get("conclusion") == "success" for j in jobs):
            out.append(run["id"])
    return out


def artifact_run(workflow: str, job: str, name: str, sha: str, get: Api | None = None) -> int | None:
    """The newest such run that still holds the artifact NAME, or None."""
    get = get or api
    try:
        for rid in green_runs(workflow, job, sha, get):
            arts = get(f"actions/runs/{rid}/artifacts?per_page=100&name={urllib.parse.quote(name)}").get("artifacts", [])
            if any(a.get("name") == name and not a.get("expired") for a in arts):
                print(f"push run {rid} of {workflow} built {name} for {sha[:12]}: reusing it")
                return rid
    except Exception as e:  # noqa: BLE001 - any API failure means the job does its own work
        print(f"run list failed ({e}): building")
        return None
    print(f"no push run of {workflow} on {sha[:12]} with {job} green and {name} kept: building")
    return None


def done(workflow: str, job: str, sha: str, get: Api | None = None) -> bool:
    get = get or api
    try:
        rids = green_runs(workflow, job, sha, get)
    except Exception as e:  # noqa: BLE001
        print(f"run list failed ({e}): running")
        return False
    print(f"{job} of {workflow} on {sha[:12]}: " + (f"green in push run {rids[0]}, not repeated" if rids else "not green in a push run: running"))
    return bool(rids)


def write(line: str) -> None:
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
            f.write(line + "\n")


def main(argv: list[str]) -> int:
    if len(argv) == 6 and argv[1] == "artifact":
        rid = artifact_run(*argv[2:6])
        if rid:
            write(f"run_id={rid}")
        return 0
    if len(argv) == 5 and argv[1] == "done":
        if done(*argv[2:5]):
            write("done=true")
        return 0
    print("usage: ci_same_commit.py artifact WORKFLOW JOB NAME SHA | done WORKFLOW JOB SHA", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
