#!/usr/bin/env python3
"""Merge origin/main into the current branch; conflicts only in generated files are resolved by regenerating them.

Used before pushing a PR branch (AGENTS.md). Standard library only (the regenerators are the repository's own tools).
It refuses when main merges without a conflict: a "behind" PR needs no merge, and each such push costs a full CI run (AGENTS.md).

    python3 tools/fondi_main.py [--no-checks] [--force]
Exit 0: merged and `pre_pr.py --fast` green (or already up to date). 1: conflicts in human files (merge left open, files printed).
2: checks red. 3: refused, no real conflict with main (nothing changed; --force merges anyway).
"""
from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PY = sys.executable

# generated file -> regeneration command (several files may share one command: it runs once)
GENERATI: dict[str, list[str]] = {
    "docs/schemi/tools-1.json": ["env", "MZLAB_UPDATE_STEPS=1", "cargo", "test", "-p", "mzlab-cli", "--lib", "llm_tools"],
    "docs/schemi/steps-cli-1.json": ["env", "MZLAB_UPDATE_STEPS=1", "cargo", "test", "-p", "mzlab-cli", "--lib", "flow_ms2"],
    "docs/schemi/steps-1.json": ["env", "MZLAB_UPDATE_STEPS=1", "cargo", "test", "-p", "mzlab-feat", "--test", "steps"],
    "docs/schemi/steps-attributio-1.json": ["env", "MZLAB_UPDATE_STEPS=1", "cargo", "test", "-p", "mzlab-feat", "--test", "steps_attributio"],
    "docs/schemi/records-1.json": ["env", "MZLAB_UPDATE_STEPS=1", "cargo", "test", "-p", "mzlab-feat", "--test", "steps_attributio"],
    "docs/schemi/steps-tabui-1.json": ["env", "MZLAB_UPDATE_STEPS=1", "cargo", "test", "-p", "mzlab-chem", "--test", "steps_tabui"],
    "docs/agenti/mappa.md": [PY, "tools/indice.py"],
}
# help_snapshot.txt is NOT here: it also lists the invocations a branch added, and taking main's copy would drop them (merge it by hand, then MZLAB_UPDATE_HELP=1)
# the command reference of the manual: one page per family, all written by one run of tools/manual_cli.py (the binary is `cargo run -p mzlab-cli` unless $MZLAB_CLI is set)
for _page in ["reference.md", *(p.name for p in (ROOT / "docs" / "manual" / "cli").glob("ref-*.md"))]:
    GENERATI[f"docs/manual/cli/{_page}"] = [PY, "tools/manual_cli.py"]


def git(root: Path, *args: str, check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True, check=check)


def conflitto(root: Path) -> bool | None:
    """True when merging origin/main would conflict, False when it is clean, None when main is already in HEAD."""
    if git(root, "merge-base", "--is-ancestor", "origin/main", "HEAD", check=False).returncode == 0:
        return None
    return git(root, "merge-tree", "--write-tree", "HEAD", "origin/main", check=False).returncode != 0


def main_has_file(root: Path, path: str) -> bool:
    """True when origin/main holds `path` as a regular file (not deleted, not a link)."""
    r = git(root, "ls-tree", "origin/main", "--", path, check=False)
    return r.returncode == 0 and r.stdout.split()[:1] in (["100644"], ["100755"])


def unmerged(root: Path) -> list[str]:
    return git(root, "diff", "--name-only", "--diff-filter=U").stdout.split()


def local_edits(root: Path, generati, resuming: bool) -> list[str]:
    """Generated files with local changes. While resuming a merge, staged merge results and unmerged pages are not edits."""
    bad = []
    for f in generati:
        line = git(root, "status", "--porcelain", "--", f, check=False).stdout.rstrip("\n")
        if not line or "U" in line[:2] or line[:2] in ("AA", "DD"):
            continue
        if not resuming or line[1] != " ":
            bad.append(f)
    return bad


def resolve_generated(root: Path, generati, conflicts: list[str], ident: list[str], out) -> int:
    """Take the main side of each conflicted generated page, regenerate the set, stage it and finish the merge."""
    # a generator writes every file it owns, also the ones that did not conflict: none may be a link or leave the checkout (a branch could carry a link to a file elsewhere)
    outside = [f for f in generati if (root / f).is_symlink() or not (root / f).resolve().is_relative_to(root.resolve())]
    if outside:
        out("refused: generated files that are links or leave the checkout (merge left open): " + ", ".join(sorted(outside)))
        return 1
    # every conflicted page needs a plain file on main: check all of them before touching any
    if any(not main_has_file(root, f) for f in conflicts):
        out("a generated file was deleted on main or is not a plain file there: resolve it by hand (merge left open)")
        return 1
    if any(git(root, "checkout", "--theirs", "--", f, check=False).returncode for f in conflicts):
        out("a generated file has no main side: resolve it by hand (merge left open)")
        return 1
    for cmd in {tuple(generati[f]) for f in conflicts}:
        out("regenerating: " + " ".join(cmd))
        subprocess.run(cmd, cwd=root, check=True)
    # stage the whole generated set that exists (a generator rewrites every page), but never an ignored local file such as the code map
    tracked = [f for f in generati if ((root / f).exists() or f in conflicts) and git(root, "check-ignore", "-q", "--", f, check=False).returncode != 0]
    git(root, "add", "-A", "--", *tracked)
    git(root, *ident, "-c", "core.editor=true", "commit", "--no-edit")
    out("generated files taken from main and regenerated: " + ", ".join(conflicts))
    return 0


def fondi(root: Path = ROOT, generati: dict[str, list[str]] = GENERATI, out=print, force: bool = False) -> int:
    """0 merged (conflicts in generated files resolved), 1 conflicts left in human files, 3 refused: no real conflict.

    Run again inside an open merge (after the human files are resolved and staged) to finish the generated pages."""
    git(root, "fetch", "-q", "origin", "main")
    resuming = git(root, "rev-parse", "-q", "--verify", "MERGE_HEAD", check=False).returncode == 0
    # the generators rewrite files the merge never touches: local edits to them would be lost
    dirty = local_edits(root, generati, resuming)
    if dirty:
        out("refused: uncommitted changes in generated files (commit or discard them first): " + ", ".join(sorted(dirty)))
        return 1
    # a runner has no git identity: use a placeholder one only when none is configured
    ident = [] if git(root, "config", "user.email", check=False).stdout.strip() else ["-c", "user.name=fondi_main", "-c", "user.email=fondi_main@invalid"]
    if resuming:
        conflicts = unmerged(root)
        if not conflicts:
            out("a merge is open and nothing is unmerged: finish it with git commit")
            return 1
    else:
        c = conflitto(root)
        if c is None:
            out("main is already in this branch: nothing to merge")
            return 0
        if not c and not force:
            out("refused: main merges without a conflict, so this branch needs no merge (a behind PR is fine; the merge thread squashes it).")
            out("Each merge push costs a full CI run. Use --force only when the branch needs code that is new on main.")
            return 3
        m = git(root, *ident, "merge", "--no-edit", "origin/main", check=False)
        if m.returncode == 0:
            return 0
        conflicts = unmerged(root)
        if not conflicts:
            out("merge failed without conflicts: " + (m.stderr or m.stdout).strip()[:300])
            return 1
    umani = [f for f in conflicts if f not in generati]
    if umani:
        out("conflicts in files to resolve by hand (merge left open):")
        for f in umani:
            out("  " + f)
        return 1
    return resolve_generated(root, generati, conflicts, ident, out)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--no-checks", action="store_true", help="skip pre_pr.py --fast")
    ap.add_argument("--force", action="store_true", help="merge even without a conflict (the branch needs code that is new on main)")
    a = ap.parse_args()
    r = fondi(force=a.force)
    if r:
        return r
    if a.no_checks:
        return 0
    return 2 if subprocess.run([PY, "tools/pre_pr.py", "--fast"], cwd=ROOT).returncode else 0


if __name__ == "__main__":
    sys.exit(main())
