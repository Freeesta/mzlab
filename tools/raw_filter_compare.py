#!/usr/bin/env python3
"""Compare the Thermo filter strings (MS:1000512) of an mzML mzLab wrote with those of an msconvert mzML of the same .raw.

Usage: python3 tools/raw_filter_compare.py MZLAB.mzML MSCONVERT.mzML [--json]
Spectra are paired by scan number; only the spectra the reference has are compared. Each kind of difference (numbers masked) is
counted once with its first example. Exit 0 when every filter is equal, 1 when some differ, 2 on a usage error.
"""
import json
import re
import sys
from collections import Counter

SPECTRUM = re.compile(r'<spectrum [^>]*id="([^"]+)"')
FILTER = re.compile(r'MS:1000512"[^>]*value="([^"]*)"')


def filters(path: str) -> dict[str, str]:
    """Filter string of each spectrum, keyed by scan number (or the whole id when it has none)."""
    out, scan = {}, None
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            for chunk in line.split("><"):
                m = SPECTRUM.search(chunk if chunk.startswith("<") else "<" + chunk)
                if m:
                    n = re.search(r"scan=(\d+)", m.group(1))
                    scan = n.group(1) if n else m.group(1)
                f = FILTER.search(chunk)
                if f and scan is not None:
                    out[scan] = f.group(1).replace("&amp;", "&")
    return out


def compare(ours: dict[str, str], ref: dict[str, str]) -> dict:
    kinds, first = Counter(), {}
    for scan, want in ref.items():
        got = ours.get(scan)
        if got != want:
            key = (re.sub(r"[\d.]+", "#", got or "-"), re.sub(r"[\d.]+", "#", want))
            kinds[key] += 1
            first.setdefault(key, {"scan": scan, "mzlab": got, "msconvert": want})
    return {
        "compared": len(ref),
        "differ": sum(kinds.values()),
        "kinds": [dict(first[k], count=n) for k, n in kinds.most_common()],
    }


def main(argv: list[str]) -> int:
    args = [a for a in argv if a != "--json"]
    if len(args) != 2:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    res = compare(filters(args[0]), filters(args[1]))
    if "--json" in argv:
        print(json.dumps(res, indent=1))
    else:
        print(f"{res['compared']} spectra compared, {res['differ']} differ")
        for k in res["kinds"]:
            print(f"  {k['count']}x scan {k['scan']}: mzLab {k['mzlab']!r} | msconvert {k['msconvert']!r}")
    return 1 if res["differ"] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
