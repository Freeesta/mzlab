"""Shared helpers of the private validation of the identification and of the analogue search (WP-H8/H9): the MassBank library of the data repository and the DDA
MS2 of the photocatalysis series (not in this repository). The checks run in tests/test_librerie_rust.py (the Rust engine is the only one); this file keeps the
data locations, the loader of the targets (stored in the data repository) and the query reader. The compound is never named here."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from dati_percorsi import percorso  # noqa: E402


def _targets():
    """Targets and expected analogue shifts of the real series: they live in the data repository, never here ({} without it)."""
    f = percorso("validazione/identificazione_hr/targets.json")
    if not (f and f.is_file()):
        return {}, {}
    d = json.loads(f.read_text(encoding="utf-8"))
    return {k: tuple(v) for k, v in d["targets"].items()}, {k: tuple(v) for k, v in d["expect_analog"].items()}


TARGETS, EXPECT_ANALOG = _targets()   # name -> (m/z, RT from, RT to); name -> (delta precursor, modified cosine)


def _data():
    """The MassBank library file and the HRMS folder of the data repository, or None (also without the targets file)."""
    lib, hrms = percorso("dati/librerie/massbank_eu_qft_pos.msp"), percorso("dati/HRMS")
    if TARGETS and lib and lib.is_file() and hrms and list(hrms.glob("*/*_TiO2_t010min.mzML")):
        return {"lib": lib, "hrms": hrms}
    return None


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
