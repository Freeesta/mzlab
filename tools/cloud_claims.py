"""Cross-clone leases. Only the coordinator assigns/releases. Workers start on the assigned branch."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import uuid

import pr_queue

REF = "refs/heads/agent-claims"
ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SLOTS = 12  # active tasks; MZLAB_CLAIM_SLOTS overrides


def coordinator():
    """The coordinator owner name. Default Claude; MZLAB_COORDINATOR overrides it."""
    return os.environ.get("MZLAB_COORDINATOR", "Claude")


def git(*args, data=None):
    return subprocess.check_output(["git", *args], cwd=ROOT, input=data, text=True).strip()


def read():
    git("fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "origin",
        REF + ":refs/remotes/origin/agent-claims")
    head = git("rev-parse", "refs/remotes/origin/agent-claims")
    return head, json.loads(git("show", head + ":claims.json"))


def publish(head, claims):
    blob = git("hash-object", "-w", "--stdin", data=json.dumps(claims, indent=2, sort_keys=True) + "\n")
    tree = git("mktree", data=f"100644 blob {blob}\tclaims.json\n")
    parent = ["-p", head] if head else []
    commit = git("commit-tree", tree, *parent, "-m", "Update agent reservations " + uuid.uuid4().hex)
    # A stale sibling cannot fast-forward the branch. Never force or retry a stale snapshot.
    git("push", "--quiet", "origin", commit + ":" + REF)


def reserve(claims, task, branch, owner, paths, hours, prs):
    paths = pr_queue.validate(paths)
    if task in claims or any(c["branch"] == branch for c in claims.values()):
        raise SystemExit("Existing assignment. Reconcile before reassigning.")
    # Open PRs of other branches are only a warning. Active reservations of others block.
    for line in pr_queue.conflicts(paths, prs):
        print("Warning: overlap with open PR " + line, file=sys.stderr)
    busy = list(pr_queue.conflicts(paths, {k: c["paths"] for k, c in claims.items()}))
    if busy:
        raise SystemExit("Overlap with " + " / ".join(busy))
    # Slots count tasks, not agents. Expired leases free their slot. The coordinator always fits.
    active = sum(c["expires"] > time.time() for c in claims.values())
    if owner != coordinator() and active >= int(os.environ.get("MZLAB_CLAIM_SLOTS", DEFAULT_SLOTS)):
        raise SystemExit("All task slots occupied. Check pending reviews.")
    claims[task] = dict(branch=branch, owner=owner, paths=sorted(paths), expires=int(time.time()) + hours * 3600)


def checkout_id():
    path = Path(git("rev-parse", "--absolute-git-dir")) / "mzlab-worker-id"
    if not path.exists():
        with path.open("x") as f:
            f.write(uuid.uuid4().hex)
    return path.read_text().strip()


def check(claims, branch, files, worker, *, required=False):
    found = False
    for task, c in claims.items():
        if branch != c["branch"]:
            if pr_queue.overlaps(files, c["paths"]):
                raise SystemExit(f"Files reserved by {task} ({c['owner']})")
            continue
        found = True
        if not worker or c.get("checkout") != worker or time.time() >= c["expires"]:
            raise SystemExit(f"Inactive or foreign checkout for {task}. Stop and reconcile.")
        for path in files:
            if not any(path == p or path.startswith(p + "/") for p in c["paths"]):
                raise SystemExit(f"Outside {task}: {path}")
    if required and not found:
        raise SystemExit("No assignment for this branch. Check GitHub Issues.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["list", "reserve", "start", "release", "renew"])
    parser.add_argument("task", nargs="?")
    parser.add_argument("paths", nargs="*")
    parser.add_argument("--branch")
    parser.add_argument("--owner")
    parser.add_argument("--hours", type=int, choices=range(1, 25), default=4)
    a = parser.parse_args()
    head, claims = read()
    if a.action == "list":
        for task, c in claims.items():
            state = "expired" if time.time() >= c["expires"] else "active" if c.get("checkout") else "reserved"
            print(task, c["owner"], c["branch"], state, *c["paths"])
        return
    if not a.task:
        parser.error("task required")
    if a.action == "reserve":
        if not a.owner or not a.branch:
            parser.error("--owner and --branch required")
        git("check-ref-format", "--branch", a.branch)
        reserve(claims, a.task, a.branch, a.owner, a.paths, a.hours, pr_queue.open_files(a.branch))
    else:
        if a.task not in claims:
            parser.error("Unknown task")
        c = claims[a.task]
        if a.action == "release":
            del claims[a.task]
        elif a.action == "renew":
            if time.time() >= c["expires"]:
                parser.error("Expired. Reconcile and release before assigning again.")
            c["expires"] = max(c["expires"], int(time.time()) + a.hours * 3600)
        else:
            branch = git("branch", "--show-current")
            if branch != c["branch"] or a.owner != c["owner"]:
                parser.error("Wrong branch or owner")
            worker = checkout_id()
            already = "checkout" in c
            c.setdefault("checkout", worker)
            check(claims, branch, [], worker, required=True)
            if already:
                return
    publish(head, claims)


if __name__ == "__main__":
    main()
