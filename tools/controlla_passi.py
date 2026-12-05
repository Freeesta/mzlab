"""Lists the Flow steps that have no line in docs/agenti/cli-passi.md.

A step has a line when a list line (`- ...`) of that file names its id in backticks, alone or with a version (`tp.link@2`).
The ids come from `gate_release.step_ids` (the binary when installed, else the exported docs/schemi/steps*-1.json). Standard library only.

    python3 tools/controlla_passi.py      # one FAIL line per step without a line, exit 1 if any
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gate_release  # noqa: E402

ROOT = gate_release.ROOT
DOC = "docs/agenti/cli-passi.md"


def missing(root: Path) -> list[str]:
    """Ids of the steps that no list line of cli-passi.md names, in registry order, without repeats."""
    path = root / DOC
    lines = [x for x in path.read_text(encoding="utf-8").splitlines() if x.startswith("- ")] if path.is_file() else []
    named = {m for x in lines for m in re.findall(r"`([a-z_]+\.[a-z_0-9]+)(?:@\d+)?`", x)}
    return list(dict.fromkeys(i for i in gate_release.step_ids(root) if i not in named))


def main() -> int:
    gaps = missing(ROOT)
    for i in gaps:
        print(f"FAIL {DOC}: step `{i}` has no line -> add one line (file, inputs, output, test)")
    if not gaps:
        print(f"OK every step has a line in {DOC}")
    return 1 if gaps else 0


if __name__ == "__main__":
    sys.exit(main())
