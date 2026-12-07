#!/usr/bin/env python3
"""CI (pages.yml, job `smoke`): unpacks the Pages artifact of `assemble` (the tar that `deploy` publishes) into site/, so the smoke round of
tools/verifica.py opens those very bytes. Every file gets the time of now: tools/prepara_sito.py (run by tools/verifica.py) then finds site/ newer
than the checkout and builds nothing. A site it would build again is refused here: the round would try another site than the published one.
Usage: ci_sito_pages.py ARTIFACT.tar"""
import sys
import tarfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import prepara_sito  # noqa: E402


def unpack(tar: Path, site: Path) -> int:
    """The files of `tar` into the new folder `site`, all with the time of now; returns how many."""
    if site.exists():
        raise SystemExit(f"{site} already exists: the smoke round opens the artifact alone")
    now = time.time()
    with tarfile.open(tar) as t:
        members = t.getmembers()
        for m in members:
            m.mtime = now
        t.extractall(site, members=members, filter="data")
    return sum(m.isfile() for m in members)


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    n = unpack(Path(argv[0]), prepara_sito.ROOT / "site")
    if not prepara_sito.up_to_date():
        print("site/ is not the built site (no engine .wasm, or a source newer than it): tools/prepara_sito.py would build another one", file=sys.stderr)
        return 1
    print(f"site/ holds the {n} files of the Pages artifact")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
