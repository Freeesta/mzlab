"""Shared helpers of the private validation of the identification and of the analogue search (WP-H8/H9): the MassBank library of the data repository and the DDA
MS2 of the photocatalysis series (not in this repository). The checks run in tests/test_librerie_rust.py (the Rust engine is the only one); this file keeps the
data locations, the targets and the query reader. The compound is never named here."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from dati_percorsi import percorso  # noqa: E402


def _data():
    """The MassBank library file and the HRMS folder of the data repository, or None."""
    lib, hrms = percorso("dati/librerie/massbank_eu_qft_pos.msp"), percorso("dati/HRMS")
    if lib and lib.is_file() and hrms and list(hrms.glob("*/*_TiO2_t010min.mzML")):
        return {"lib": lib, "hrms": hrms}
    return None


TARGETS = {"parent": (317.1642, 5.55, 5.85), "315": (315.1485, 5.15, 5.45), "291": (291.1485, 4.5, 4.75), "331": (331.1435, 4.6, 4.85),
           "319": (319.1435, 5.3, 5.5), "247": (247.1223, 2.6, 2.85)}
EXPECT_ANALOG = {"315": (-2.0159, 0.81), "291": (-26.0154, 0.75), "331": (13.9796, 0.84), "319": (1.9791, 0.72), "247": (-70.0419, 0.88)}      # (delta precursor, modified cosine) of the specification


def _queries(hrms):
    import sys
    sys.path.insert(0, str(ROOT))
    from mzlab.reader.mzml import Run
    out, allq = {}, []
    for fn in ("t002min", "t010min", "t020min", "t045min"):                  # the TP show up at different times: every target is looked for in the four files
        f = next(hrms.glob(f"*/*_TiO2_{fn}.mzML")); r = Run(str(f))
        for k, (mz, lo, hi) in TARGETS.items():
            for s in r.scans:
                if s.level == 2 and lo <= s.rt <= hi and abs((s.iso[0] + s.iso[1]) / 2 - mz) <= 0.005:
                    a, b = r.read(s.index)
                    if len(a):
                        out.setdefault(k, []).append({"rt": float(s.rt), "prec": float((s.iso[0] + s.iso[1]) / 2), "peaks": [[float(x), float(y)] for x, y in zip(a, b)]})
        if fn == "t010min":
            for s in r.scans:
                if s.level == 2:
                    a, b = r.read(s.index)
                    allq.append({"rt": float(s.rt), "prec": float((s.iso[0] + s.iso[1]) / 2), "peaks": [[float(x), float(y)] for x, y in zip(a, b)]})
    return out, allq
