"""Local recovery across worktrees. Never store file contents or CI logs."""
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT).decode("utf-8", "surrogateescape").rstrip("\n")


def directory():
    return ROOT / git("rev-parse", "--git-common-dir")


def guard(db_path, task, files):
    if not db_path.exists():
        if task:
            raise SystemExit("Missing reservation database. Check with the coordinator.")
        return
    db = sqlite3.connect(db_path.resolve().as_uri() + "?mode=ro", uri=True)
    try:
        active = {name: json.loads(paths) for name, paths in db.execute(
            "SELECT task, paths FROM claims WHERE expires > ?", (time.time(),))}
    finally:
        db.close()
    if task and task not in active:
        raise SystemExit("Unknown or expired task. Confirm ownership before continuing.")
    for path in files:
        for name, paths in active.items():
            if name != task and any(path == p or path.startswith(p + "/") or p.startswith(path + "/") for p in paths):
                raise SystemExit(f"{path} reserved by {name}. Coordinate before pushing.")
        if task and not any(path == p or path.startswith(p + "/") for p in active[task]):
            raise SystemExit(f"{path} outside reservation for {task}")


def snapshot():
    task = os.getenv("MZLAB_TASK")
    db = Path(os.environ.get("MZLAB_CLAIMS_DB") or directory() / "mzlab-claims.sqlite")
    head = git("rev-parse", "HEAD")
    if task or db.exists():
        base = git("merge-base", "origin/main", head)
        changed = git("diff", "--name-only", "--no-renames", "-z", base)
        extra = git("ls-files", "--others", "--exclude-standard", "-z")
        guard(db, task, filter(None, (changed + extra).split("\0")))
    return dict(branch=git("branch", "--show-current"), head=head, task=task,
                dirty=bool(git("status", "--porcelain")), worktree=str(ROOT))


def record(info, status):
    db = sqlite3.connect(directory() / "mzlab-checkpoints.sqlite")
    try:
        with db:
            db.execute("CREATE TABLE IF NOT EXISTS checkpoints(branch TEXT, tree TEXT, stamp INTEGER, data TEXT, PRIMARY KEY(branch, tree))")
            db.execute("INSERT OR REPLACE INTO checkpoints VALUES(?,?,?,?)",
                       (info["branch"], info["worktree"], int(time.time()), json.dumps(dict(info, status=status))))
    finally:
        db.close()


def recent():
    path = directory() / "mzlab-checkpoints.sqlite"
    if not path.exists():
        return
    db = sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True)
    try:
        for stamp, data in db.execute("SELECT stamp, data FROM checkpoints ORDER BY stamp DESC LIMIT 10"):
            print(time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(stamp)), data)
    finally:
        db.close()


if __name__ == "__main__":
    recent()
