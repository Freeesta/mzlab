Read docs/coda/BRIEF.md.

# MZML-XML-RESYNC: one broken element does not refuse a whole mzML

**Goal.** Owner's rule (11 Dec 2026): a partly unreadable file still opens with what is readable. The tolerance study (`docs/studies/TOLERANT_READERS_STUDY.md`, case M4a) overwrote four characters of one empty `<binary>` element of a library mzML: the XML of that one spectrum is no longer well formed, and the whole file was refused (`err.file.xml`, exit 4). Unknown elements, unknown cvParams, a newer `version` attribute and wrong index offsets are already tolerated (cases M1, M2, M5).

**Read first.** `crates/mzlab-core/src/mzml/` (`parse_loop`, which READ-PARTIAL-ALL changed for cut files: start from its PR), `crates/mzlab-core/src/idxwalk.rs` and `idxread.rs` (the offset index), `docs/agenti/reader-coverage.md`.

**Do.**
1. On an XML error inside a `<spectrum>` or `<chromatogram>`, skip to the next `<spectrum ` or `<chromatogram ` start (from the offset index when it is sound, else by scanning the bytes) and go on; the broken item is damaged and counted (`warn.file.damaged`, id and the XML error named). An error outside the lists (header, `run`) keeps today's error unless the lists can still be found.
2. The same for mzXML `<scan>` elements.
3. Tests: synthetic mzML and mzXML with one broken element in the middle: the others are read, exit 3, the item named; same bytes in site, app and CLI.

**Done means.** Case M4a rebuilt in a temp folder opens with all spectra but one and the warning. `python3 tools/pre_pr.py` green.

**Out of scope.** Unknown compression terms (SILENT-DAMAGE-CHECKS).

**Follow-ups.** Closing step of the brief.
