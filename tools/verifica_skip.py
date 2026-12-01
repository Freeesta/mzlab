"""Lists of tools/verifica.py: the known reds (tools/noti_rossi.txt) and the e2e allowed to SKIP in CI (tools/skip_ammessi.txt), and the CI rule on SKIP."""
from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read_list(f: Path) -> dict[str, str]:
    """`name | rest` per line of a list file, `#` comments."""
    out: dict[str, str] = {}
    if f.exists():
        for l in f.read_text(encoding="utf-8").splitlines():
            if l.strip() and not l.lstrip().startswith("#"):
                n, _, why = l.partition("|")
                out[n.strip()] = why.strip()
    return out


def known_reds() -> dict[str, str]:
    """tools/noti_rossi.txt: `name | browser | first failure line (a fragment) | reason` per line. Only that failure on that browser is NOTO."""
    return read_list(ROOT / "tools" / "noti_rossi.txt")


def is_known(name: str, notes: list[str], known: dict[str, str], browser: str) -> bool:
    """A FAIL is a known red only when the browser is the listed one and the first failure line holds the recorded fragment; any other failure of the same script is red."""
    if name not in known or not notes or notes[0].startswith(("TIMEOUT budget", "NUOVO")):
        return False
    b, _, rest = (x.strip() for x in known[name].partition("|"))
    frag = rest.partition("|")[0].strip()
    return b == browser and bool(frag) and frag in notes[0]


def allowed_skips() -> dict[str, str]:
    """tools/skip_ammessi.txt: `name | reason` per line, `#` comments: the e2e that may SKIP in CI (private data, .dam files)."""
    return read_list(ROOT / "tools" / "skip_ammessi.txt")


def ci_skips(results: list, allowed: dict[str, str], ci: bool) -> list:
    """In CI (GITHUB_ACTIONS) an e2e SKIP outside the allow-list is a FAIL, "no browser" included: a script that did not run its checks is never green."""
    if not ci:
        return results
    return [(n, "FAIL", dt, [f"SKIP in CI, not in tools/skip_ammessi.txt: {notes[0] if notes else '?'}"] + notes[1:])
            if st == "SKIP" and n.startswith("e2e") and n not in allowed else (n, st, dt, notes) for n, st, dt, notes in results]
