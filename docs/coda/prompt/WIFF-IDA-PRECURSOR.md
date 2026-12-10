Read docs/coda/BRIEF.md.

# WIFF-IDA-PRECURSOR: precursor m/z, intensity and charge of SCIEX IDA product-ion scans

**Goal.** On a `.wiff` acquired by IDA (a `DDERealTimeData` stream), every product-ion scan carries its real precursor. Today `dependent_scans` (`crates/mzlab-core/src/wiff/mod.rs`) sets `precursor = None` on those experiments, so MS2 scans of IDA runs have no precursor in the index, mzML, search by precursor or library matching. The first paper covers `.wiff`, so this matters.

**Why.** External audit of 10 Dec 2026 (claim true on main): `dde_records` and `DdeEntry` in `wiff/dad.rs` already decode the 32-byte records (precursor m/z, MS1 intensity, charge, flags; row `cycle * (n_exp - 1) + (exp - 1)`, `docs/agenti/wiff-full-spec.md` section 4.2) and are tested, but nothing calls them (`not_carried` of `wiff/reader.rs` says so).

**Read first.** `docs/agenti/wiff-full-spec.md` 4.2, `docs/agenti/wiff.md`, `wiff-variants.md`, `crates/mzlab-core/tests/wiff_ida.rs`, `tools/wiff_riferimento.py` (synthetic writer), `WIFF-HEADERS-REF-PUBLIC` in CODA-2 (public IDA files, owner's Mac).

**Do.**
- Load the records once per sample in `open_wiff`; look up `(cycle, experiment)` in `blocks` (`ScanEntry` precursor) and `spectrum_of` / `extra_of` (`Spectrum.precursor`, charge, `<precursorList>`).
- Keep a missing or unreadable `DDERealTimeData` as today (no precursor, no invented value); log the choice.
- Extend the synthetic writer with a `DDERealTimeData` stream; no real values.
- Update `not_carried`, `wiff.md`, the `.mzidx` precursor column and the CLI `--json` listing; site, app and CLI give the same bytes.

**Done means.** An IDA test file shows the precursor, intensity and charge in `.mzidx`, mzML and the CLI; non-IDA files keep identical `.mzidx` and mzML SHA-256; `wiff_ida.rs` extended; parity test across site, app and CLI; `python3 tools/pre_pr.py` green.

**Out of scope.** TOF blocks (WIFF-TOF-READ), multi-period methods.

**Follow-ups.** Closing step of the brief.
