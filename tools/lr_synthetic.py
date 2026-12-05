#!/usr/bin/env python3
"""Synthetic unit-resolution (QTRAP-like Q1 profile) LC-MS benchmark with ground truth and decoys. A TOOL for the tests (numpy only), not runtime code:
`crates/mzlab-cli/src/flow_lr_bench_tests.rs` runs it into a temp dir and scores the feature chain against `LR_bench-s<N>_truth.json`.

    python3 tools/lr_synthetic.py OUT_DIR [--seed N] [--jitter DA]

Writes `LR_bench-s<N>.mzML` (60 compounds + 12 decoy pairs + background), `LR_bench-blank-s<N>.mzML` (same background, no compounds, other noise draw)
`LR_bench-noise-s<N>.mzML` (no compounds and no background: only the Poisson counts and the single-scan spikes) and the truth. `--replicates N` writes N noise replicates of one sample (`make_replicate_series`); `--drift-series` writes instead
the 8-sample series of the screening across samples (`make_drift_series`: the same 24 ions in every sample, the m/z axis of each moved by -0.2..+0.2 Da, as profile and as centroid mzML); `--offset-series` the 5 samples `offs-s<k>.mzML` shifted by +0.24 +- 0.05 Da (the offset of the 3200 QTRAP); `--floor-series` the 3 profile samples `floor-s<k>.mzML` with other noise (other estimated floors). Same seed and jitter = same bytes (structure from the seed, noise from separate streams; scalar libm exp as in `dati_sintetici`).
Intensity = ion counts x GAIN (counts per second at a 50 ms dwell); heights in the truth are in counts.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from dati_sintetici import _exp, _spec, _write  # noqa: E402  (helpers only: their own output stays untouched)

FWHM_MZ = 0.7                   # Da, Gaussian profile of a unit-resolution quadrupole
FWHM_RT = 6.0                   # s
TAIL_S = 2.4                    # s, scale of the exponential tail on the right of the chromatographic peak
OFFSET = 0.1                    # Da, calibration offset of the whole file
GAIN = 20.0                     # counts -> intensity (cps)
GRID = np.round(np.arange(100.0, 400.0 + 1e-9, 0.1), 1)
N_SCANS = 900                   # ~1 s/scan over 15 min
SIG_MZ = FWHM_MZ / 2.3548
SIG_RT = FWHM_RT / 2.3548
HALF = 30                       # grid points either side of an ion (3 Da, ~10 sigma)
OFFS = np.arange(-HALF, HALF + 1)
N_COMP, N_PAIRS, N_BG, N_SPIKES = 60, 12, 40, 300


def _structure(seed: int) -> dict:
    """Ions of the sample: compounds (mono + isotopes), decoy pairs and the constant background."""
    rng = np.random.default_rng(seed)
    ions, comps, pairs = [], [], []

    def add(cid, kind, mz, rt, h):
        ions.append({"compound": cid, "kind": kind, "mz_exact": round(float(mz), 4), "mz": round(float(mz) + OFFSET, 4),
                     "rt_s": round(float(rt), 3), "height": round(float(h), 1)})

    for c in range(N_COMP):
        mz = rng.uniform(120.0, 380.0)
        rt = rng.uniform(60.0, 840.0)
        h = float(np.exp(rng.uniform(np.log(100.0), np.log(20000.0))))
        cl = bool(rng.random() < 0.25)
        nc = int(mz / 13.0)
        add(c, "mono", mz, rt, h)
        add(c, "iso", mz + 1.0034, rt, h * 0.011 * nc)
        if cl:
            add(c, "iso", mz + 1.9970, rt, h * 0.32)
        comps.append({"id": c, "cl": cl, "mz": round(mz + OFFSET, 4), "rt_s": round(rt, 3), "height": round(h, 1)})
    for p in range(N_PAIRS):
        a = N_COMP + 2 * p
        mz = rng.uniform(130.0, 370.0)
        rt = rng.uniform(80.0, 820.0)
        dm = rng.uniform(0.4, 0.6)
        drt = rng.uniform(0.0, 8.0)
        h = float(np.exp(rng.uniform(np.log(600.0), np.log(6000.0))))
        add(a, "decoy", mz, rt, h)
        add(a + 1, "decoy", mz + dm, rt + drt, h * rng.uniform(0.5, 2.0))
        pairs.append({"a": a, "b": a + 1, "dm": round(float(dm), 4), "drt_s": round(float(drt), 3)})
    bg = [{"mz": round(float(m), 4), "height": round(float(h), 1)}
          for m, h in zip(rng.uniform(105.0, 395.0, N_BG), np.exp(rng.uniform(np.log(20.0), np.log(300.0), N_BG)))]
    return {"ions": ions, "compounds": comps, "pairs": pairs, "background": bg}


def _chrom(rt_s: float, apex: float):
    """Gaussian of FWHM 6 s with an exponential tail on the right, maximum 1 at the apex."""
    x = rt_s - apex
    return _exp(-0.5 * (x / SIG_RT) ** 2) * np.where(x > 0, _exp(-x / TAIL_S * 0.15), 1.0)


def _write_run(path: Path, st: dict, noise_seed: int, jitter: float, compounds: bool, background: bool = True) -> None:
    rng = np.random.default_rng(noise_seed)
    ions = st["ions"] if compounds else []
    bg = st["background"] if background else []
    mzs = np.array([i["mz"] for i in ions] + [b["mz"] for b in bg])
    rts = np.array([i["rt_s"] for i in ions] + [0.0] * len(bg))
    hts = np.array([i["height"] for i in ions] + [b["height"] for b in bg])
    const = np.array([False] * len(ions) + [True] * len(bg))
    # spikes: one scan, one position (electronic or chemical bursts), other draw in each file
    sp_scan = rng.integers(0, N_SCANS, N_SPIKES)
    sp_mz = rng.uniform(100.0, 400.0, N_SPIKES)
    sp_h = np.exp(rng.uniform(np.log(50.0), np.log(2000.0), N_SPIKES))
    specs = []
    for s in range(N_SCANS):
        t = s + 0.5
        shift = rng.normal(0.0, jitter) if jitter > 0 else 0.0
        amp = hts * np.where(const, 1.0, _chrom(t, rts))
        k = amp > 0.2
        m = np.concatenate([mzs[k], sp_mz[sp_scan == s]]) + shift
        a = np.concatenate([amp[k], sp_h[sp_scan == s]])
        lam = np.zeros(GRID.size)
        if m.size:
            c0 = np.rint((m - GRID[0]) / 0.1).astype(int)
            idx = c0[:, None] + OFFS[None, :]
            x = GRID[np.clip(idx, 0, GRID.size - 1)] - m[:, None]
            v = a[:, None] * _exp(-0.5 * (x / SIG_MZ) ** 2)
            v = np.where((idx >= 0) & (idx < GRID.size), v, 0.0)
            np.add.at(lam, np.clip(idx, 0, GRID.size - 1).ravel(), v.ravel())
        counts = rng.poisson(lam)
        keep = counts > 0
        specs.append(_spec(s, t / 60.0, GRID[keep], counts[keep] * GAIN, profile=True, filt="+ p ESI Q1MS [100.000-400.000]"))
    _write(path, specs, [])


def make(out: Path, seed: int = 1, jitter: float = 0.05) -> list[Path]:
    out.mkdir(parents=True, exist_ok=True)
    st = _structure(seed)
    a, b, tr = out / f"LR_bench-s{seed}.mzML", out / f"LR_bench-blank-s{seed}.mzML", out / f"LR_bench-s{seed}_truth.json"
    _write_run(a, st, seed + 1000, jitter, True)
    _write_run(b, st, seed + 2000, jitter, False)
    nz = out / f"LR_bench-noise-s{seed}.mzML"
    _write_run(nz, st, seed + 3000, jitter, False, background=False)
    tr.write_text(json.dumps({"seed": seed, "jitter": jitter, "offset": OFFSET, "fwhm_mz": FWHM_MZ, "fwhm_rt_s": FWHM_RT, "gain": GAIN, **st},
                             indent=1), encoding="utf-8")
    return [a, b, nz, tr]


DRIFTS = (-0.2, -0.15, -0.1, -0.05, 0.05, 0.1, 0.15, 0.2)   # Da, the m/z axis of each sample of the drift series
DRIFT_IONS = tuple(130.2 + 9.7 * k for k in range(24))        # nominal m/z with the mass defect 0.2, 9.7 Da apart (no two within 1 Da)
DRIFT_SCANS = 60                                              # 1 s each
FLOORS = (70.0, 25.0, 5.0)                                    # counts, the noise of each sample of the floor series: the first file estimates the highest floor
OFFSETS = (0.19, 0.22, 0.24, 0.26, 0.29)                      # Da, the instrument offset of each sample of the offset series: +0.24 +- 0.05


def make_drift_series(out: Path, profile: bool, seed: int = 1, drifts: tuple = DRIFTS, prefix: str = "drift", mislabel: bool = False, baseline: tuple = ()) -> list[Path]:
    """`drifts` (`DRIFTS`) samples `<prefix>-s<k>.mzML` of the same ions (apex in RT from the seed, height 2e4 counts), each with its m/z axis moved by its drift: profile
    scans on the 0.1 Da grid (Gaussian of FWHM 0.7 Da, Poisson counts) or one centroid per ion; `mislabel` writes those centroid points under a PROFILE label (MS:1000128, `+ p`),
    as a reader that flags a whole instrument family does. `baseline` (profile only) is the mean count of the noise on every grid point of each sample: the noise lump of the
    intensities, and the floor estimated from it, differ between the samples. The same seed gives the same bytes."""
    out.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(seed)
    apex = rng.uniform(8.0, DRIFT_SCANS - 8.0, len(DRIFT_IONS))
    height = np.exp(rng.uniform(np.log(5000.0), np.log(20000.0), len(DRIFT_IONS)))
    paths = []
    for k, drift in enumerate(drifts):
        noise = np.random.default_rng(seed * 100 + k)
        specs = []
        for s in range(DRIFT_SCANS):
            t = s + 0.5
            amp = height * _chrom(t, apex)
            m = np.array(DRIFT_IONS) + drift
            if profile:
                lam = np.full(GRID.size, float(baseline[k])) if baseline else np.zeros(GRID.size)
                c0 = np.rint((m - GRID[0]) / 0.1).astype(int)
                idx = c0[:, None] + OFFS[None, :]
                x = GRID[np.clip(idx, 0, GRID.size - 1)] - m[:, None]
                v = np.where((idx >= 0) & (idx < GRID.size), amp[:, None] * _exp(-0.5 * (x / SIG_MZ) ** 2), 0.0)
                np.add.at(lam, np.clip(idx, 0, GRID.size - 1).ravel(), v.ravel())
                counts = noise.poisson(lam)
                keep = counts > 0
                specs.append(_spec(s, t / 60.0, GRID[keep], counts[keep] * GAIN, profile=True, filt="+ p ESI Q1MS [100.000-400.000]"))
            else:
                keep = amp > 0.2
                specs.append(_spec(s, t / 60.0, np.round(m[keep], 4), np.round(amp[keep] * GAIN, 1), profile=mislabel, filt="+ p ESI Q1MS [100.000-400.000]" if mislabel else "+ c ESI Q1MS [100.000-400.000]"))
        path = out / f"{prefix}-s{k}.mzML"
        _write(path, specs, [])
        paths.append(path)
    return paths


RT_SHIFTS = (0.0, 6.0, 9.0, 9.0)                              # s, how late each sample of the RT series runs (0, 0.1, 0.15, 0.15 min)
RT_SCANS = 75                                                 # 1 s each: room for the latest apex
RT_LATE = (0.0, 0.0, 33.0, 33.0)                              # s, the late RT series: the last two samples 0.55 min late (above the 0.5 min of the RT map)
RT_LATE_SCANS = 100                                           # 1 s each: room for the latest apex of the late series
RT_LATE_WEAK = 0.02                                           # the last ion of the last late sample at this share of its height: under the minimum height, filled


def make_rt_series(out: Path, seed: int = 1, prefix: str = "rts", shifts=RT_SHIFTS, scans: int = RT_SCANS, weak: float = 1.0) -> list[Path]:
    """`shifts` centroid samples `<prefix>-s<k>.mzML` of the ions of the drift series (no m/z drift), every apex of sample k later by `shifts[k]` s,
    and `<prefix>-ref.json` with the internal reference (the first ion: its m/z and apex in the first sample, min) for `features --rt-ref`; the last ion
    of the last sample at `weak` of its height. Same seed = same bytes."""
    out.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(seed)
    apex = rng.uniform(8.0, DRIFT_SCANS - 8.0, len(DRIFT_IONS))
    height = np.exp(rng.uniform(np.log(5000.0), np.log(20000.0), len(DRIFT_IONS)))
    paths = []
    for k, late in enumerate(shifts):
        specs = []
        h = height.copy()
        if k == len(shifts) - 1:
            h[-1] *= weak
        for s in range(scans):
            t = s + 0.5
            amp = h * _chrom(t, apex + late)
            keep = amp > 0.2
            m = np.array(DRIFT_IONS)
            specs.append(_spec(s, t / 60.0, np.round(m[keep], 4), np.round(amp[keep] * GAIN, 1), filt="+ c ESI Q1MS [100.000-400.000]"))
        path = out / f"{prefix}-s{k}.mzML"
        _write(path, specs, [])
        paths.append(path)
    ref = out / f"{prefix}-ref.json"
    ref.write_text(json.dumps({"mz": DRIFT_IONS[0], "rt": round(float(apex[0]) / 60.0, 4), "shifts_min": [x / 60.0 for x in shifts]}), encoding="utf-8")
    return paths + [ref]


def make_replicate_series(out: Path, seed: int = 1, n: int = 4, jitter: float = 0.05, prefix: str = "rep") -> list[Path]:
    """`prefix`-s<k>.mzML: `n` replicates of the benchmark sample of `seed` (same compounds, one noise draw each) as unit-resolution profile scans. The
    strong ions come out as two or three rows a fraction of a Da and of a scan apart in some of the files (a broad top or a shoulder cut off), and the
    areas of a replicate set do not vary enough for a correlation across files to tell. Same seed = same bytes."""
    out.mkdir(parents=True, exist_ok=True)
    st = _structure(seed)
    paths = []
    for k in range(n):
        path = out / f"{prefix}-s{k}.mzML"
        _write_run(path, st, seed * 1000 + 5000 + k, jitter, True)
        paths.append(path)
    return paths


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("out", type=Path)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--jitter", type=float, default=0.05, help="sigma of the per-scan mass jitter, Da")
    ap.add_argument("--drift-series", choices=("profile", "centroid", "mislabelled"), help="write the 8-sample drift series in this mode instead of the benchmark (mislabelled: centroid points under a profile label)")
    ap.add_argument("--offset-series", choices=("profile", "centroid"), help="write the 5-sample series with the instrument offsets `OFFSETS` (+0.24 +- 0.05 Da) in this mode")
    ap.add_argument("--floor-series", action="store_true", help="write the 3-sample profile series `floor-s<k>.mzML` whose noise, and so the floor each file estimates, differs (`FLOORS`)")
    ap.add_argument("--rt-series", action="store_true", help="write the 4 centroid samples `rts-s<k>.mzML` whose apexes run later by `RT_SHIFTS`, and `rts-ref.json` (the internal reference)")
    ap.add_argument("--rt-late", action="store_true", help="write the 4 samples `rtl-s<k>.mzML` of the RT series late by `RT_LATE` (the last ion of the last one weak, `RT_LATE_WEAK`) and `rtl-ref.json`")
    ap.add_argument("--replicates", type=int, metavar="N", help="write N replicates of the benchmark sample (`make_replicate_series`) instead of the benchmark")
    n = ap.parse_args()
    if n.rt_series:
        files = make_rt_series(n.out, n.seed)
    elif n.rt_late:
        files = make_rt_series(n.out, n.seed, "rtl", RT_LATE, RT_LATE_SCANS, RT_LATE_WEAK)
    elif n.replicates:
        files = make_replicate_series(n.out, n.seed, n.replicates, n.jitter)
    elif n.floor_series:
        files = make_drift_series(n.out, True, n.seed, (0.0, 0.0, 0.0), "floor", baseline=FLOORS)
    elif n.offset_series:
        files = make_drift_series(n.out, n.offset_series == "profile", n.seed, OFFSETS, "offs")
    else:
        files = make_drift_series(n.out, n.drift_series == "profile", n.seed, mislabel=n.drift_series == "mislabelled") if n.drift_series else make(n.out, n.seed, n.jitter)
    for f in files:
        print(f)
