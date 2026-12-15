#!/usr/bin/env python3
"""Pre-push check: a push may not carry a merge of main that main did not need.

    python3 tools/controlla_fondi.py REMOTE_SHA LOCAL_SHA     # what tools/hook_pre_push.sh runs
Each new merge commit whose second parent is already in origin/main is tested with `git merge-tree`: if its first parent and that
main merge cleanly, the merge was not needed (a "behind" branch needs none, and every such push costs a full CI run, AGENTS.md).
Exit 0: nothing to say, or MZLAB_MAIN_MERGE_OK=1 (the coordinator verified that GitHub asks for an updated branch). 1: refused.
`tools/fondi_main.py` is the tool that merges main when it really conflicts.
"""
from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

ZERO = "0" * 40


def git(root: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True)


def new_commits(root: Path, remote: str, local: str) -> list[str]:
    """Merge commits (two parents) that the push adds: those of local not in the remote head, or not in origin/main for a new branch."""
    base = "origin/main" if remote in ("", ZERO) else remote
    r = git(root, "rev-list", "--merges", "--parents", f"{base}..{local}")
    return r.stdout.splitlines() if r.returncode == 0 else []


def unneeded(root: Path, remote: str, local: str) -> list[str]:
    """The merge commits of main that merge cleanly with their first parent (no conflict, so no reason to merge)."""
    out = []
    for line in new_commits(root, remote, local):
        sha, *parents = line.split()
        if len(parents) != 2:
            continue
        first, second = parents
        if git(root, "merge-base", "--is-ancestor", second, "origin/main").returncode != 0:
            continue    # a merge of another branch, not of main
        if git(root, "merge-tree", "--write-tree", "--no-messages", first, second).returncode == 0:
            out.append(sha)
    return out


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parent.parent
    bad = unneeded(root, argv[0], argv[1])
    if not bad:
        return 0
    print("This push merges main with no conflict (" + ", ".join(s[:9] for s in bad) + "): a behind branch needs no merge, "
          "and each such push costs a full CI run. Reset the branch to the commit before the merge and push again, "
          "or set MZLAB_MAIN_MERGE_OK=1 when the coordinator verified that GitHub asks for an updated branch.", file=sys.stderr)
    return 0 if os.environ.get("MZLAB_MAIN_MERGE_OK") == "1" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
