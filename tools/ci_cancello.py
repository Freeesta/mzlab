"""Deploy gate of pages.yml: waits until the required checks of a pull request have finished on the pushed commit of main; exit 0 when all of them succeeded,
1 as soon as one did not (the deploy then does not start and the previous site stays published). Without «Require branches to be up to date» two pull requests
green alone can break main together: this is the barrier between such a commit and the public site.
Usage: ci_cancello.py [SHA] | --deploy-decision; reads GITHUB_TOKEN, GITHUB_REPOSITORY, GITHUB_SHA, GITHUB_API_URL (job needs `actions: read`)."""
import json
import os
import sys
import time
import urllib.request
from typing import Callable

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ci_attendi_job import verdict  # noqa: E402

# the summary job of each workflow: each one is red when a job it stands for is red (pytest: shards, rust-ok: every Rust job, sito: sito-e2e and its .wasm builds)
REQUIRED = {
    "test.yml": ["pytest (ubuntu-latest, 3.11)", "pytest (ubuntu-latest, 3.14)", "browser (ubuntu-latest, chromium)", "javascript", "tipi (tsc)"],
    "rust.yml": ["changes", "rust-ok"],
    "sito-rust.yml": ["sito-changes", "sito"],
}
POLL = 60
TIMEOUT = 150 * 60
# a workflow that neither the listing nor its own query shows for this many polls in a row never started (renamed, path filter): fail now, not after TIMEOUT
MISSING_POLLS = 10
PAGES = 10  # listing pages of 100 runs read per poll


def api(path: str) -> dict:
    base = os.environ.get("GITHUB_API_URL", "https://api.github.com")
    req = urllib.request.Request(f"{base}/repos/{os.environ['GITHUB_REPOSITORY']}/{path}",
                                 headers={"Authorization": f"Bearer {os.environ['GITHUB_TOKEN']}", "Accept": "application/vnd.github+json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def runs_of(sha: str) -> list[dict]:
    """Every push run of the commit, all pages."""
    out: list[dict] = []
    for page in range(1, PAGES + 1):
        got = api(f"actions/runs?head_sha={sha}&event=push&per_page=100&page={page}")["workflow_runs"]
        out += got
        if len(got) < 100:
            break
    return out


def direct_of(sha: str, wf: str) -> list[dict]:
    """The push runs of one workflow on the commit, asked on their own (the listing above once omitted a run that existed)."""
    return api(f"actions/workflows/{wf}/runs?head_sha={sha}&event=push&per_page=100")["workflow_runs"]


def later_of(wf: str, run_id: int) -> dict | None:
    """The newest push run of a workflow on main when it is newer than `run_id` (a commit that follows the one of that run), else None."""
    got = api(f"actions/workflows/{wf}/runs?branch=main&event=push&per_page=30")["workflow_runs"]
    newer = [r for r in got if r["id"] > run_id]
    return max(newer, key=lambda r: r["id"]) if newer else None


def jobs_of(run_id: int) -> list[dict]:
    return api(f"actions/runs/{run_id}/jobs?filter=latest&per_page=100")["jobs"]


def superseded(run_id: int, runs: list[dict]) -> str | None:
    """The id of a NEWER pages.yml run on main that is queued, running or green (it publishes the newer site); failed, cancelled and skipped ones do not count."""
    for r in runs:
        if r["id"] > run_id and r.get("conclusion") not in ("failure", "cancelled", "skipped", "timed_out", "startup_failure"):
            return str(r["id"])
    return None


def pages_runs() -> list[dict]:
    return api("actions/workflows/pages.yml/runs?branch=main&event=push&per_page=30")["workflow_runs"]


def newest(runs: list[dict]) -> dict[str, dict]:
    """The newest run of each required workflow (a re-run keeps its id and shows its latest attempt)."""
    out: dict[str, dict] = {}
    for r in runs:
        wf = r.get("path", "").split("@")[0].rsplit("/", 1)[-1]
        if wf in REQUIRED and (wf not in out or r["id"] > out[wf]["id"]):
            out[wf] = r
    return out


def check(sha: str, runs: Callable[[str], list[dict]], jobs: Callable[[int], list[dict]],
          direct: Callable[[str, str], list[dict]] = direct_of, later: Callable[[str, int], dict | None] = later_of) -> tuple[str | None, list[str]]:
    """('ok' | 'fail: ...' | None while running, workflows with no run yet). Logs what each poll found per workflow."""
    listed = runs(sha)
    found = newest(listed)
    for wf in REQUIRED:
        if wf not in found:
            own = [r for r in direct(sha, wf) if r.get("head_sha", sha) == sha]
            if own:
                found[wf] = max(own, key=lambda r: r["id"])
                print(f"  {wf}: not in the listing ({len(listed)} runs returned), found by its own query: run {found[wf]['id']}", flush=True)
    missing = [wf for wf in REQUIRED if wf not in found]
    for wf in missing:
        print(f"  {wf}: not listed ({len(listed)} runs returned) and its own query is empty", flush=True)
    pending = False
    for wf, run in list(found.items()):
        # test, rust and sito-rust of main keep only the newest waiting run (their concurrency group): the run of an older commit ends "cancelled" and never tests it. Its
        # changes are in the tree of the newer commit, so that commit's run (the newest, or the one it is replaced by) stands for it; none newer: the gate stays closed.
        while run.get("conclusion") == "cancelled":
            nxt = later(wf, run["id"])
            if not nxt:
                break
            print(f"  {wf}: run {run['id']} was replaced by a newer commit of main, judging run {nxt['id']} ({nxt.get('head_sha', '?')[:12]}) instead", flush=True)
            run = found[wf] = nxt
        js = jobs(run["id"])
        v = verdict(js, REQUIRED[wf])
        print(f"  {wf}: run {run['id']} status {run.get('status')} conclusion {run.get('conclusion')}; required jobs: {v or 'running'}", flush=True)
        if v and v.startswith("fail"):
            return f"{wf} {v} ({run.get('html_url', run['id'])})", missing
        pending = pending or v is None
    return (None if pending or missing else "ok"), missing


def wait(sha: str, runs: Callable[[str], list[dict]] = runs_of, jobs: Callable[[int], list[dict]] = jobs_of,
         sleep: Callable[[float], None] = time.sleep, timeout: float = TIMEOUT,
         direct: Callable[[str, str], list[dict]] = direct_of, later: Callable[[str, int], dict | None] = later_of) -> int:
    start = time.monotonic()
    absent = 0
    while True:
        try:
            v, missing = check(sha, runs, jobs, direct, later)
            absent = absent + 1 if missing else 0
            if absent >= MISSING_POLLS:
                v = (f"fail: no push run on this commit: {', '.join(missing)} (absent from the listing and from the workflow's own query "
                     f"for {MISSING_POLLS} polls in a row)")
        except OSError as e:  # a transient API error must not close the gate: try again at the next poll
            print(f"API error, retrying: {e}", flush=True)
            v = None
        if v == "ok":
            print(f"gate open: the required checks of {sha[:12]} are green", flush=True)
            return 0
        if v:
            print(f"gate closed, the site is not deployed: {v}", flush=True)
            return 1
        if time.monotonic() - start > timeout:
            print(f"gate closed: required checks still running after {timeout / 60:.0f} min", flush=True)
            return 1
        sleep(POLL)


def deploy_decision(run_id: int, runs: Callable[[], list[dict]] = pages_runs) -> str:
    """'stale=true' when a newer pages run owns the publication, else 'stale=false'. An API error means deploy: the gate already passed for this commit,
    and a commit that changes no site files starts no pages run, so refusing on a doubt would strand the site."""
    try:
        newer = superseded(run_id, runs())
    except OSError as e:
        print(f"API error, deploying: {e}", flush=True)
        newer = None
    print(f"newer pages run: {newer or 'none'}", flush=True)
    return f"stale={'true' if newer else 'false'}"


if __name__ == "__main__":
    if sys.argv[1:2] == ["--deploy-decision"]:  # writes stale=true|false to $GITHUB_OUTPUT
        out = deploy_decision(int(os.environ["GITHUB_RUN_ID"]))
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
            f.write(out + "\n")
        sys.exit(0)
    sys.exit(wait(sys.argv[1] if len(sys.argv) > 1 else os.environ["GITHUB_SHA"]))
