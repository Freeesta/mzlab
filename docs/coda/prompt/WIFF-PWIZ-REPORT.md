Read docs/coda/BRIEF.md.

# WIFF-PWIZ-REPORT: Per-file proof that mzLab reads .wiff like msconvert

**Goal.** `tools/valida/wiff_vs_pwiz.py DIR --pwiz DIR2 --out report.json` compares, for each `.wiff` sample, the mzML that `mzlab-cli` writes with the one msconvert (ProteoWizard) writes: number of spectra and chromatograms, MS level, polarity, scan mode, MRM transitions (Q1, Q3, CE), retention times, m/z and intensity arrays, TIC. It prints one row per sample with the largest differences and a pass/fail against stated tolerances, plus `report.md` for the paper's supplement.

**Why.** Stage 2 of `docs/studies/PUBLICATION_ROADMAP.md`: the central claim of the first paper. The vendor reading thread already compared some files; this makes it one reproducible command over the public set of WIFF-PUBLIC-SET and over the owner's files (results on those stay in `mzlab-dati`).

**Read first.** `docs/agenti/wiff.md`, `docs/agenti/cli-convert.md`, the comparison already used by the vendor coverage work (search `pwiz` and `coverage` in `docs/agenti/INDICE.md` and `tools/`), `tools/validate_feat.py` for the style of a validation tool.

**Done means.** 1. Reuse the existing comparison code if there is one; do not write a second one. 2. Tolerances are parameters with their defaults printed (default: exact for m/z and intensity, 1e-6 min for RT); every difference is listed, nothing hidden. 3. Tests on synthetic mzML pairs (`MzmlWriter`) cover equal, shifted and missing spectra. 4. Same input, same `report.json` bytes. 5. msconvert output is an input, never run by the tool.

**Out of scope.** Downloading files, quantitation.

**Follow-ups.** Closing step of the brief.
