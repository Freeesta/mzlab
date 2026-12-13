#!/usr/bin/env python3
"""Queue drift: compare the `## Queue` sections of recent pull requests with docs/coda/CODA.md and CODA-2.md.

Task PRs never edit the queue, so a row they finish stays in CODA.md and a row they promise is never written
unless somebody applies their `## Queue` section. This tool finds both gaps and keeps ONE open issue titled
"Queue drift" up to date (closed when there is nothing left); the coordinator's hourly sweep turns it into a
docs-only queue PR. Format it reads: lines `Remove: ID, ID` and `Add: ID, ID`, and for each added id a heading
`### ID` followed by the prompt (first line `Read docs/coda/BRIEF.md.`). Usage: `python3 tools/coda_drift.py
[--days 3] [--print] [--prs-json FILE]` (without --print it needs `gh` and a token with issues:write).
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ID_RE = re.compile(r"\b[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+\b")
if __package__:
    from .controlla_coda import ID_RE as TASK_ID
else:
    from controlla_coda import ID_RE as TASK_ID

REMOVE_ID = re.compile(r"\b" + TASK_ID.pattern + r"\b")
TITLE = "Queue drift"


def queue_section(body: str) -> str | None:
    m = re.search(r"^##\s*Queue\s*$(.*?)(?=^##\s|^---\s*$|\Z)", body or "", re.S | re.M | re.I)
    return m.group(1) if m else None


def parse(body: str) -> dict | None:
    """Remove ids, Add ids and the ids that have a `### ID` prompt block; None without a Queue section."""
    sec = queue_section(body)
    if sec is None:
        return None
    rem, add = [], []
    for line in sec.splitlines():
        m = re.match(r"\s*(?:[-*]\s*)?(Remove|Add)\b[^:\n]*:(.*)$", line, re.I)
        if m:
            head = re.split(r"\(|\bneeds\b|\bafter\b|\. |;", m.group(2))[0]
            if m.group(1).lower() == "remove":
                rem.extend(REMOVE_ID.findall(head))
            else:
                add.extend(ID_RE.findall(head))
    prompts = set()
    for m in re.finditer(r"^###\s+`?(" + ID_RE.pattern + r")`?\s*$(.*?)(?=^###\s|\Z)", sec, re.S | re.M):
        if "Read docs/coda/BRIEF.md" in m.group(2):
            prompts.add(m.group(1))
    return {"remove": rem, "add": add, "prompts": prompts}


def queue_ids(root: Path = ROOT) -> tuple[set[str], set[str]]:
    rows = set()
    for name in ("CODA.md", "CODA-2.md"):
        for line in (root / "docs/coda" / name).read_text().splitlines():
            if line.startswith("| ") and "prompt/" in line:
                rows.add(line.split("|")[1].strip())
    files = {p.stem for p in (root / "docs/coda/prompt").glob("*.md")}
    return rows, files


def findings(prs: list[dict], rows: set[str], files: set[str]) -> list[str]:
    out = []
    for pr in sorted(prs, key=lambda p: p["number"]):
        n, merged = pr["number"], bool(pr.get("merged_at"))
        info = parse(pr.get("body") or "")
        if info is None:
            continue
        if merged:
            out += [f"remove row `{i}` (done by #{n})" for i in info["remove"] if i in rows]
            out += [f"add row `{i}` promised by #{n} (prompt {'in its body' if i in info['prompts'] else 'missing: write it'})"
                    for i in info["add"] if i not in rows and i not in files]
        else:
            out += [f"open #{n}: `Add: {i}` has no `### {i}` prompt block (fine if the PR writes it in CODA.md itself)" for i in info["add"]
                    if i not in info["prompts"] and i not in files]
        text = pr["title"] + " " + pr.get("head", {}).get("ref", "").upper().replace("_", "-")
        if merged:
            for i in rows:
                if re.search(r"\b" + re.escape(i) + r"\b", text) and i not in info["remove"]:
                    out.append(f"row `{i}` is named by merged #{n} but not under its Remove: check it")
    return sorted(set(out))


def gh(*args: str, stdin: str | None = None) -> str:
    return subprocess.run(["gh", *args], input=stdin, capture_output=True, text=True, check=True).stdout


def recent_prs(days: int) -> list[dict]:
    since = (datetime.now(timezone.utc) - timedelta(days=days)).strftime("%Y-%m-%dT%H:%M:%SZ")
    prs = []
    for page in (1, 2, 3):
        prs += json.loads(gh("api", f"repos/{{owner}}/{{repo}}/pulls?state=closed&sort=updated&direction=desc&per_page=100&page={page}"))
    prs = [p for p in prs if p.get("merged_at") and p["merged_at"] >= since]
    for page in (1, 2, 3):
        prs += json.loads(gh("api", f"repos/{{owner}}/{{repo}}/pulls?state=open&per_page=100&page={page}"))
    return prs


def sync_issue(report: str) -> None:
    found = json.loads(gh("api", "repos/{owner}/{repo}/issues?state=open&per_page=100"))
    cur = next((i for i in found if i["title"] == TITLE and "pull_request" not in i), None)
    if not report and cur:
        gh("api", "-X", "PATCH", f"repos/{{owner}}/{{repo}}/issues/{cur['number']}", "-f", "state=closed")
    elif report and cur:
        gh("api", "-X", "PATCH", f"repos/{{owner}}/{{repo}}/issues/{cur['number']}", "-f", f"body={report}")
    elif report:
        gh("api", "-X", "POST", "repos/{owner}/{repo}/issues", "-f", f"title={TITLE}", "-f", f"body={report}")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--days", type=int, default=3)
    ap.add_argument("--print", action="store_true", help="print the findings, touch no issue")
    ap.add_argument("--prs-json", help="read the pull requests from a file instead of the API")
    a = ap.parse_args()
    prs = json.load(open(a.prs_json)) if a.prs_json else recent_prs(a.days)
    rows, files = queue_ids()
    found = findings(prs, rows, files)
    report = ("Rows of `docs/coda/CODA.md` out of step with recent pull requests. Apply them in one docs-only queue PR "
              "(`tools/controlla_coda.py` must pass); the issue closes by itself when nothing is left.\n\n"
              + "\n".join(f"- {f}" for f in found)) if found else ""
    if a.print or a.prs_json:
        print(report or "queue in step")
    else:
        sync_issue(report)
    return 0


if __name__ == "__main__":
    sys.exit(main())
