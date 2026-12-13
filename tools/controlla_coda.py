"""Offline checks for the reusable task briefs. GitHub Issues own all queue state.

    python3 tools/controlla_coda.py    # check prompt names, structure and size
    python3 tools/coda_drift.py --print    # compare GitHub issues with recent PRs
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BRIEF_LINE = "Read docs/coda/BRIEF.md."
MAX_BRIEF, MAX_PROMPT, MAX_ID = 6_000, 3_500, 24
ID_RE = re.compile(r"[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*")
SECTIONS = ("**Goal.**", "**Read first.**", "**Done means.**", "**Out of scope.**", "**Follow-ups.**")


def peggiori(root: Path = ROOT) -> list[str]:
    coda_dir = root / "docs/coda"
    bad = []
    brief = coda_dir / "BRIEF.md"
    if not brief.is_file():
        bad.append("docs/coda/BRIEF.md: missing -> every prompt starts from it")
    elif brief.stat().st_size > MAX_BRIEF:
        bad.append(f"docs/coda/BRIEF.md: {brief.stat().st_size} B over {MAX_BRIEF} B -> shorten it")
    for p in sorted((coda_dir / "prompt").glob("*.md")):
        rel = p.relative_to(root).as_posix()
        if not ID_RE.fullmatch(p.stem) or len(p.stem) > MAX_ID:
            bad.append(f"{rel}: id `{p.stem}` must be upper case words joined by hyphens, at most {MAX_ID} characters")
        if p.stat().st_size > MAX_PROMPT:
            bad.append(f"{rel}: {p.stat().st_size} B over {MAX_PROMPT} B -> shorten it")
        body = p.read_text(encoding="utf-8")
        if body.split("\n", 1)[0].strip() != BRIEF_LINE:
            bad.append(f"{rel}: its first line must be exactly `{BRIEF_LINE}`")
        for sec in SECTIONS:
            if not re.search(rf"^{re.escape(sec)}", body, re.M):
                bad.append(f"{rel}: missing the section {sec}")
    return bad


if __name__ == "__main__":
    errors = peggiori()
    for error in errors:
        print("FAIL " + error)
    if not errors:
        print("docs/coda: task briefs consistent")
    sys.exit(1 if errors else 0)
