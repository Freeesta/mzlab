Read docs/coda/BRIEF.md.

# SPEC-BG-SUBTRACT

**Goal.** Subtract a background spectrum from a spectrum: the spectrum at a peak (one scan or the average of an RT range) minus the average spectrum of one or two background RT ranges chosen by the user (before and after the peak).

**Why.** The Xcalibur comparison study of 9 Dec 2026 (`docs/studies/XCALIBUR_COMPARISON.md`) found this as the most used Qual Browser action missing in mzLab. mzLab has the average spectrum of an interval, chromatographic background correction of a trace and the subtraction of a whole reference file (`cmd.subref`), but no spectrum minus background spectrum. Users read a clean spectrum of a co-eluting or weak peak this way.

**Read first.** `grep -n 'spectrum\|average' docs/agenti/INDICE.md`, then the spectrum area file; the average spectrum route (right click `ctx.spec.avgSel`), `crates/mzlab-cli/src/cmd/` spectrum commands (`spectrum get`), the composite spectrum code.

**Scope.**
- Engine (Rust): `subtract(peak_range, bg_ranges, tolerance)` on centroid and profile spectra; m/z matching with a tolerance in ppm or Da (state the default and print it); negative results clipped to zero and counted in the output; the ranges and scan counts written in the result.
- Site: chromatogram right click, "Subtract background spectrum…": drag the peak range, then one or two background ranges; the result opens as a spectrum panel titled with the three ranges; Download and the usual spectrum actions work on it.
- App: same; CLI `spectrum subtract FILE --rt A-B --bg C-D [--bg E-F] [--tol 5ppm] --json`, stable keys, exit codes, schema, listed in the catalogs.
- Parity test site, app, CLI on a synthetic mzML with a constant background ion and a peak ion.

**Done means.** On the synthetic file the background ion is gone and the peak ion keeps its intensity minus the background mean; the three routes give the same bytes; `python3 tools/pre_pr.py` green.

**Out of scope.** Automatic choice of the background ranges (a follow-up row if wanted); MS2 spectra subtraction.

**Follow-ups.** Closing step of the brief.
