Read docs/coda/BRIEF.md.

# SILENT-DAMAGE-CHECKS: the damage that still passes in silence is said

**Goal.** Owner's rule (11 Dec 2026): what mzLab cannot read is said clearly. The tolerance study (`docs/studies/TOLERANT_READERS_STUDY.md`) found four reads that changed data with no word. Its own PR closed three: a scan whose arrays are implausible (negative m/z, m/z going back down, one m/z repeated many times) is left out and counted (`readers::plausible`, `err.file.scanImplausible`), Shimadzu records that do not decode are counted as losses, and an mzML array whose decoded count differs from `defaultArrayLength` (an unknown compression term) is a damaged spectrum (`err.file.mzmlArrayLength`). One case remains, case T3 of `python3 tools/tolerance_sweep.py run`: junk bytes in the trailer of a Thermo `.raw` (the per-scan parameters at the tail of the file) change header values of a few scans (conversion parameters, AGC flag) and the file converts with exit 0 and no warning. The points are right; the header is not.

**Read first.** `crates/mzlab-core/src/rawreader/extra.rs` (`user_params`, the trailer to userParams), `vendor/opentfraw/src/reader.rs` (the trailer records, `scan_params`), `crates/mzlab-core/src/conv.rs` (`conversion/1` is written before the scans, so a count found while writing cannot go there today), READ-REPORT-ONE's PR (the read report, which can carry counts found during the read).

**Do.**
1. Thermo trailer: a numeric value no instrument writes (not finite, magnitude above 1e30, or nonzero below 1e-30) is not written as the value: the userParam is left out and the scan carries `mzLab damaged header` with the field names. The count of such scans goes into the read report (`parts`, `damaged headers: N scans`) and the CLI stderr, exit 3 like a partial read (the header is part of the data the user trusts).
2. mzML: when an `indexedmzML` carries a `fileChecksum`, compare it on open (in the background in the site) and say `warn.file.checksum` when it differs. Measure the cost on a large file first; above a few percent of the open time, run it only in `file validate` and the convert report.
3. A NaN or infinite RT or TIC in one row of an index stops the read today (`readers_finite.rs`, `index`): leave that row out and count it like a damaged scan, unless the index has no usable row.
4. Run `python3 tools/tolerance_sweep.py run` before and after; T3 must leave `silent`; regenerate `docs/reader-tolerance.md` with `table --write`.
5. Tests with synthetic data for each point; the same bytes in site, app and CLI.

**Done means.** No `silent` row in `docs/reader-tolerance.md`, or the remaining one explained there. `python3 tools/pre_pr.py` green.

**Out of scope.** Repairing data. Unknown versions (RAW-VERSION-NEAREST, VERSION-NEAREST-OTHERS).

**Follow-ups.** Closing step of the brief.
