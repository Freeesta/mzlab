"""The maker's name of the experiment of a scan from its filter text: Python reference of `crates/mzlab-core/src/scanname.rs`
(parity: `crates/mzlab-core/tests/lr_parity.rs` through `Item.info()`)."""
from __future__ import annotations

_THERMO = ("Full", "SIM", "SRM", "CRM", "Z", "Q1MS", "Q3MS")


def maker_name(f: str):
    """The maker's name of the experiment in a filter text (`crates/mzlab-core/src/scanname.rs`, reference): Thermo «Full ms2», Agilent
    «Scan», Bruker «TOF MS», Shimadzu «Q1 Scan»; None when no known reader writes it. The SCIEX tag of the scan table is Rust only."""
    f = (f or "").strip()
    a = f.removeprefix("EI ")
    if a in ("Scan", "MRM"):
        return a
    if a == "Product ion":
        return "Product Ion"
    if a.startswith("SIM ") and " ms" not in a:
        return "SIM"
    w = f.split()
    if len(w) >= 2 and w[0] == "TOF":
        return {"MS": "TOF MS", "MS2": "TOF MS2"}.get(w[1], w[1])
    if len(w) == 4 and w[1] == "event":
        return f"{w[0]} {'SIM' if w[3] == 'SIM' else 'Scan'}"
    if len(w) == 2 and w[0] == "EI":
        return "SIM" if w[1] == "SIM" else "Scan"
    i = next((k for k, x in enumerate(w) if x in _THERMO), None)
    if i is None:
        return None
    tail = []
    for x in w[i + 1:]:
        lo = x.lower()
        if not (lo in ("msx", "pr", "cnl", "cng") or (lo.startswith("ms") and lo[2:].isdigit()) or lo == "ms") or len(tail) == 2:
            break
        tail.append(x)
    return " ".join([w[i], *tail])


def maker_names(scans) -> list:
    """The distinct maker's names of the scans in order of first scan, at most 6."""
    out = []
    for s in scans:
        n = maker_name(s.filter)
        if n and n not in out:
            out.append(n)
            if len(out) == 6:
                break
    return out

