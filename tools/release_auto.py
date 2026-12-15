#!/usr/bin/env python3
"""Nightly release without a click: decides whether tonight gets a release and, with --write, prepares the version bump (release-auto.yml runs it).

    python3 tools/release_auto.py                    # decide only (dry run): print the reason, write nothing
    python3 tools/release_auto.py --json             # stable keys: release, reason, version, previous, prs, main_sha, night, switch
    python3 tools/release_auto.py --write            # decide, and on "release" bump the version files, write the changelog section and the marker
    python3 tools/release_auto.py --facts FILE       # recorded facts instead of the network (tests)

A release needs: the switch on (docs/release/AUTO and the repo variable MZLAB_RELEASE_AUTO, read from the environment), the push runs of test.yml and
rust.yml on the head of main green, the newest scheduled notte.yml run green and younger than 30 h, PRs merged since the last v* tag, no release in the last 20 h and
no automatic release PR still open; a minor X.Y.0 also needs its ticked
CHECKLIST-vX.Y.0.md already on main (the owner's yes), a patch does not. Exit codes: 0 release (prepared with --write), 3 nothing to do tonight (reason printed), 2 usage, 4 network."""
from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from zoneinfo import ZoneInfo

ROOT = Path(__file__).resolve().parent.parent
REPO = "mzCommons/mzlab"
ROME = ZoneInfo("Europe/Rome")
BRANCH = "release/auto"
# the workflows of the required checks; on main the head commit's push runs of both must be green (a push run carries only some of the
# required names, and older commits of main often have no run at all: the queue keeps only the newest)
MAIN_WORKFLOWS = ("test.yml", "rust.yml")
NIGHT_MAX_H = 30
GAP_MIN_H = 20


class Network(Exception):
    pass


def api(path: str):
    r = subprocess.run(["gh", "api", path], capture_output=True, text=True)
    if r.returncode:
        raise Network(r.stderr.strip() or f"gh api {path} failed")
    return json.loads(r.stdout)


def parse_time(s: str) -> dt.datetime:
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00"))


def switch_state(file_text: str, var: str, today: dt.date) -> tuple[bool, str]:
    """(on, why). Each of the two sources says `on` (or nothing), `off`, or `pause-until YYYY-MM-DD` (paused through that Rome date, inclusive)."""
    for name, raw in (("docs/release/AUTO", file_text), ("variable MZLAB_RELEASE_AUTO", var)):
        words = [ln.split("#", 1)[0].strip() for ln in raw.splitlines()]
        words = [w for w in words if w]
        word = words[0].lower() if words else "on"
        if word == "on":
            continue
        if word == "off":
            return False, f"switched off by {name}"
        m = re.fullmatch(r"pause-until\s+(\d{4}-\d{2}-\d{2})", word)
        if not m:
            return False, f"{name} says '{word}': expected on, off or pause-until YYYY-MM-DD (off until fixed)"
        if today <= dt.date.fromisoformat(m.group(1)):
            return False, f"paused by {name} until {m.group(1)} included"
    return True, "on"


def decide(f: dict) -> dict:
    """The verdict from gathered facts; pure, so the tests feed it recorded answers."""
    now = parse_time(f["now"])
    today = now.astimezone(ROME).date()
    out = {"release": False, "reason": "", "version": None, "previous": None, "prs": 0, "main_sha": f.get("main_sha"),
           "night": f.get("night"), "switch": None}
    on, why = switch_state(f.get("switch_file", ""), f.get("switch_var", ""), today)
    out["switch"] = why
    if not on:
        out["reason"] = why
        return out
    if f.get("open_pr"):
        out["reason"] = f"the automatic release PR #{f['open_pr']} is still open"
        return out
    last = f.get("last_release_at")
    if last and (now - parse_time(last)).total_seconds() < GAP_MIN_H * 3600:
        out["reason"] = f"a release was published at {last}, less than {GAP_MIN_H} h ago (one a day at most)"
        return out
    runs = f.get("main_runs", {})
    bad = [f"{n}: {runs.get(n) or 'no run'}" for n in MAIN_WORKFLOWS if runs.get(n) != "success"]
    if bad:
        out["reason"] = "main is not green at " + str(f.get("main_sha", "?"))[:7] + " (" + "; ".join(bad) + ")"
        return out
    night = f.get("night")
    if not night:
        out["reason"] = "no finished scheduled notte.yml run on main"
        return out
    age = (now - parse_time(night["created_at"])).total_seconds() / 3600
    if night.get("conclusion") != "success":
        out["reason"] = f"the last night run is {night.get('conclusion')}: {night.get('url', '')}"
        return out
    if age > NIGHT_MAX_H:
        out["reason"] = f"the last night run is {age:.0f} h old (max {NIGHT_MAX_H} h): {night.get('url', '')}"
        return out
    cl = f.get("changelog")
    if not cl:
        out["reason"] = "no PR merged since the last v* tag"
        return out
    if cl["version"].endswith(".0") and not f.get("checklist_ready"):
        out.update(version=cl["version"], previous=cl["previous"], prs=len(cl["prs"]))
        out["reason"] = (f"{cl['version']} is a minor release (new features): it waits for the owner's yes, i.e. a merged "
                         f"docs/release/CHECKLIST-v{cl['version']}.md with every box ticked")
        return out
    out.update(release=True, version=cl["version"], previous=cl["previous"], prs=len(cl["prs"]),
               reason=f"{len(cl['prs'])} PRs since {cl['previous']}, main and the night green")
    return out


def gather(repo: str = REPO, root: Path = ROOT) -> dict:
    """The facts from the GitHub REST API (gh api, GH_TOKEN) and the tree."""
    sw = root / "docs/release/AUTO"
    f = {"now": dt.datetime.now(dt.timezone.utc).isoformat(), "switch_file": sw.read_text(encoding="utf-8") if sw.is_file() else "",
         "switch_var": os.environ.get("MZLAB_RELEASE_AUTO", "")}
    sha = api(f"repos/{repo}/commits/main")["sha"]
    f["main_sha"] = sha
    f["main_runs"] = {}
    for wf in MAIN_WORKFLOWS:
        got = api(f"repos/{repo}/actions/workflows/{wf}/runs?branch=main&event=push&head_sha={sha}&per_page=5")["workflow_runs"]
        f["main_runs"][wf] = (got[0].get("conclusion") or got[0].get("status")) if got else None
    nr = api(f"repos/{repo}/actions/workflows/notte.yml/runs?branch=main&event=schedule&status=completed&per_page=1")["workflow_runs"]
    f["night"] = {"conclusion": nr[0]["conclusion"], "created_at": nr[0]["created_at"], "url": nr[0]["html_url"], "sha": nr[0]["head_sha"]} if nr else None
    rel = api(f"repos/{repo}/releases?per_page=10")
    pub = [r["published_at"] for r in rel if not r["draft"] and not r["prerelease"] and r.get("published_at")]
    f["last_release_at"] = max(pub) if pub else None
    owner = repo.split("/")[0]
    prs = api(f"repos/{repo}/pulls?state=open&head={owner}:{BRANCH}&per_page=10")
    f["open_pr"] = prs[0]["number"] if prs else None
    r = subprocess.run([sys.executable, str(root / "tools/changelog_prs.py"), "--dry-run", "--json"], capture_output=True, text=True)
    if r.returncode == 4:
        raise Network(r.stderr.strip())
    f["changelog"] = json.loads(r.stdout) if r.returncode == 0 else None
    if f["changelog"]:
        ck = root / f"docs/release/CHECKLIST-v{f['changelog']['version']}.md"
        f["checklist_ready"] = ck.is_file() and "- [ ]" not in ck.read_text(encoding="utf-8")
    return f


# --- the bump -------------------------------------------------------------------------------------------------------------
# (file, pattern with the old version as {v}); each must match exactly once. The list follows VERSION_FILES of tests/test_bump_rehearsal.py.
PATTERNS = [
    ("Cargo.toml", r'(\[workspace\.package\][^\[]*?^version\s*=\s*"){v}(")'),
    ("crates/mzlab-desktop/tauri.conf.json", r'(^\s*"version":\s*"){v}(")'),
    ("CITATION.cff", r'(^version:\s*"){v}(")'),
    ("mzlab/__init__.py", r'(^__version__\s*=\s*"){v}(")'),
    ("pyproject.toml", r'(^version\s*=\s*"){v}(")'),
    ("mzlab/web/version.js", r'(^window\.MZLAB_VERSION\s*=\s*"){v}(")'),
    ("mzlab/web/version.js", r'(^window\.MZLAB_BUILD\s*=\s*"){v}(\+dev")'),
    ("mzlab/web/lr.js", r'(^const VERSION\s*=\s*"){v}(")'),
]
# a workspace crate in Cargo.lock: no `source` line (registry and git crates have one)
LOCK = r'(\[\[package\]\]\nname = "[^"]+"\nversion = "){v}("\n(?!source))'


def bump(root: Path, old: str, new: str, date: str) -> list[str]:
    """Rewrites the version files; returns the files changed. Raises ValueError when a pattern does not match once."""
    changed: list[str] = []
    for rel, pat in PATTERNS:
        p = root / rel
        text = p.read_text(encoding="utf-8")
        text, n = re.subn(pat.format(v=re.escape(old)), rf"\g<1>{new}\g<2>", text, flags=re.M | re.S)
        if n != 1:
            raise ValueError(f"{rel}: the version {old} matched {n} times, expected 1")
        p.write_text(text, encoding="utf-8")
        changed.append(rel)
    cff = root / "CITATION.cff"
    text, n = re.subn(r'^(date-released:\s*")[^"]*(")', rf"\g<1>{date}\g<2>", cff.read_text(encoding="utf-8"), flags=re.M)
    if n == 1:
        cff.write_text(text, encoding="utf-8")
    zen = root / ".zenodo.json"
    if zen.is_file() and '"version"' in zen.read_text(encoding="utf-8"):
        z = zen.read_text(encoding="utf-8")
        zen.write_text(re.sub(rf'("version":\s*"){re.escape(old)}(")', rf"\g<1>{new}\g<2>", z, count=1), encoding="utf-8")
        changed.append(".zenodo.json")
    lock = root / "Cargo.lock"
    if lock.is_file():
        text, n = re.subn(LOCK.format(v=re.escape(old)), rf"\g<1>{new}\g<2>", lock.read_text(encoding="utf-8"))
        if n:
            lock.write_text(text, encoding="utf-8")
            changed.append("Cargo.lock")
    return sorted(set(changed))


def write(root: Path, verdict: dict, date: str, from_json: str | None = None) -> list[str]:
    import versione  # noqa: E402 (tools/ on sys.path)
    old = versione.versioni(root)["Cargo.toml"]
    new = verdict["version"]
    args = ["--changelog", str(root / "CHANGELOG.md"), "--date", date] + (["--from-json", from_json] if from_json else [])
    import changelog_prs  # noqa: E402
    if changelog_prs.main(args) != 0:
        raise ValueError("tools/changelog_prs.py did not write the section")
    files = ["CHANGELOG.md"] + bump(root, old, new, date)
    meta = root / "tools/metadati_software.py"
    if meta.is_file() and root == ROOT:
        subprocess.run([sys.executable, str(meta)], check=True)
        files += ["codemeta.json", "docs/biotools.json"]
    (root / "docs/release/RELEASE").write_text(f"{new} publish\n", encoding="utf-8")
    files.append("docs/release/RELEASE")
    return files


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true", help="print the verdict as JSON")
    ap.add_argument("--write", action="store_true", help="on a release verdict, bump the version and write changelog and marker")
    ap.add_argument("--facts", metavar="FILE", help="recorded facts instead of the network")
    ap.add_argument("--root", default=str(ROOT), help="tree to write (default the repository)")
    ap.add_argument("--from-json", metavar="FILE", help="recorded PR answer for changelog_prs.py (tests)")
    a = ap.parse_args(argv)
    root = Path(a.root)
    try:
        facts = json.loads(Path(a.facts).read_text(encoding="utf-8")) if a.facts else gather(root=root)
    except Network as e:
        print("ERROR network:", e, file=sys.stderr)
        return 4
    v = decide(facts)
    if v["release"] and a.write:
        date = parse_time(facts["now"]).astimezone(ROME).date().isoformat()
        try:
            v["files"] = write(root, v, date, a.from_json)
        except (ValueError, OSError, subprocess.CalledProcessError) as e:
            print("ERROR write:", e, file=sys.stderr)
            return 2
    print(json.dumps(v, indent=2) if a.json else ("release " + v["version"] + ": " if v["release"] else "no release tonight: ") + v["reason"])
    return 0 if v["release"] else 3


if __name__ == "__main__":
    sys.path.insert(0, str(ROOT / "tools"))
    sys.exit(main())
