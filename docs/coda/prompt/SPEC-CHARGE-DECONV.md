Read docs/coda/BRIEF.md.

# SPEC-CHARGE-DECONV

**Goal.** Turn a high-resolution spectrum into a list of isotope clusters with charge state and neutral monoisotopic mass (the job of the Xtract tool licensed inside Xcalibur), shown as a table and as labels on the spectrum.

**Why.** Xcalibur comparison study of 9 Dec 2026 (`docs/studies/XCALIBUR_COMPARISON.md`). mzLab groups isotopes with their charge inside the feature pipeline (`crates/mzlab-feat/src/isotopes.rs`, `post.rs`), but a single spectrum cannot be deconvolved from the Data tab or the CLI. Multiply charged ions (peptides, PEG, surfactants, dimers) are then read as wrong m/z.

**Read first.** `grep -n 'isotope\|charge' docs/agenti/INDICE.md` and those area files; `crates/mzlab-feat/src/isotopes.rs`; the spectrum commands in `crates/mzlab-cli/src/cmd/`.

**Scope.**
- Engine (Rust), reusing the feature isotope code, not a copy: for each cluster the monoisotopic m/z, charge, neutral mass, summed intensity, number of peaks, a fit score against the averagine or a given formula, and the evidence (matched peaks, ppm errors). Thresholds as `--set` parameters with printed defaults; unit-resolution spectra are refused with a clear message.
- Site/app: spectrum right click "Deconvolve charge states" → table panel (Download CSV/Excel) and optional labels "z=2, M=…" on the spectrum.
- CLI `spectrum deconvolve FILE --scan N | --rt A-B --json`, schema, catalog entry; parity test on a synthetic spectrum with z=1, 2 and 3 clusters.

**Done means.** The synthetic clusters come back with the right charge and neutral mass within 2 ppm, same bytes in site, app and CLI; `python3 tools/pre_pr.py` green.

**Out of scope.** Whole-run protein deconvolution; top-down.

**Follow-ups.** Closing step of the brief.
