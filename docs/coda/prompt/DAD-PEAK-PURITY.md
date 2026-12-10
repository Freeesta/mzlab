Read docs/coda/BRIEF.md.

# DAD-PEAK-PURITY

**Goal.** A UV peak purity check for DAD/PDA data: compare the UV spectra across a chromatographic peak (up-slope, apex, down-slope) and report a similarity score per point and a purity verdict with its threshold, as the Peak Purity action of the Xcalibur Qual Browser.

**Why.** Xcalibur comparison study of 9 Dec 2026 (`docs/studies/XCALIBUR_COMPARISON.md`): mzLab reads DAD channels, UV spectra and XWC traces (`docs/agenti/dad.md`) but cannot tell whether a UV peak hides a co-eluting compound.

**Read first.** `docs/agenti/dad.md`, `crates/mzlab-cli/src/cmd/` `dad` commands (`dad spectrum`, `dad peaks`, `dad subtract`), the UV right-click keys (`ctx.uv.*`).

**Scope.**
- Engine (Rust): for a peak (start, apex, end) take the UV spectra of each scan above a threshold of the apex, subtract the baseline spectrum at the peak edges, compute the similarity (cosine, and the angle in degrees) of each spectrum to the apex spectrum over a wavelength range; output the curve, the minimum, the threshold used (a `--set` parameter with printed default, for example the noise-derived threshold angle) and the evidence. No hidden verdict: show the numbers.
- Site/app: UV chromatogram right click on an integrated peak "Peak purity" → a small panel with the similarity curve over the peak and the numbers.
- CLI `dad purity FILE --rt A-B [--nm 220-400] --json`, schema, catalogs; parity test on synthetic DAD data with one pure peak and one with a hidden shoulder of a different spectrum.

**Done means.** The pure synthetic peak stays above the threshold and the impure one falls below it, same bytes in site, app and CLI; `python3 tools/pre_pr.py` green.

**Out of scope.** MS-based purity.

**Follow-ups.** Closing step of the brief.
