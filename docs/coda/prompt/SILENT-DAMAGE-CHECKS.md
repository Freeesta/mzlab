Read docs/coda/BRIEF.md.

# SILENT-DAMAGE-CHECKS: damaged bytes that still look like data are found and said

**Goal.** Owner's rule (11 Dec 2026): what mzLab cannot read is said clearly. The tolerance study (`docs/studies/TOLERANT_READERS_STUDY.md`) found reads that change data with no word: junk bytes near the end of a Thermo `.raw` changed a few scans (case T3), junk in the middle of a Shimadzu `.lcd` changed about a quarter of its MRM traces (H1), junk in an Agilent `MSPeak.bin` changed one scan (A5), all with exit 0 and no warning. An mzML array whose compression term is one mzLab does not know (M3) is read as if it were uncompressed floats, again with no word: its points are noise. A silent change is worse than a refusal: the user trusts numbers that are not in the file.

**Read first.** `crates/mzlab-core/src/readers_finite.rs`, `crates/mzlab-core/src/mzml/build.rs` (`array`: only zlib and numpress are known; any other compression term is ignored), the Shimadzu reader `crates/mzlab-lettori/src/shimadzu/` (`mrm.rs`, `load.rs`), Agilent `crates/mzlab-core/src/agilent/peak.rs`, `docs/agenti/reader-coverage.md`.

**Do.**
1. mzML: a binary array with a compression or encoding term that is not zlib, none or numpress is `err.file.mzmlCompression` (term and spectrum named): that spectrum is left out and counted, never decoded as floats. Same for an unknown number type. When every spectrum has it, the file is refused with that key, not with today's misleading `err.file.mzmlLengths` (case M6).
2. mzML: when the `indexedmzML` carries a `fileChecksum`, compare it on open (in the background in the site) and say `warn.file.checksum` when it differs. Check the cost on a large file first; if it is more than a few percent of the open time, run it only in `file validate` and the convert report.
3. Vendor readers: per trace and per scan, check what the format itself states: Shimadzu MRM points against the time range and point count of the segment, Agilent `MSPeak.bin` records against the `MSScan.bin` counts and ranges, Thermo packets against the event's mass range and the index's point count. A failed check makes that scan or trace damaged (left out, counted in `Losses`, key `warn.file.damaged`), with the check named.
4. Record in the study, for each of T3, H1, A5, M3, which check now catches it; when none can (the bytes are a plausible spectrum), say so in `docs/agenti/reader-coverage.md`.
5. Tests: synthetic files of each family with junk written in one trace or scan; the damaged item is left out and named, the others are equal to the clean file. Same bytes in site, app and CLI.

**Done means.** The four silent cases of the study, rebuilt in a temp folder from the library, either give a warning naming the damaged items or are recorded as undetectable with the reason. `python3 tools/pre_pr.py` green.

**Out of scope.** Repairing data. One implausible scan that stops the whole read (SCAN-SANITY-ONE).

**Follow-ups.** Closing step of the brief.
