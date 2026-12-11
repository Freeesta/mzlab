Read docs/coda/BRIEF.md.

# VERSION-NEAREST-OTHERS: SCIEX, Agilent and Bruker files with a new block version or field type open with what can be checked

**Goal.** Owner's request (11 Dec 2026): a file from new instrument software must still show what mzLab can read. The tolerance study (`docs/studies/TOLERANT_READERS_STUDY.md`) found three readers that refuse the whole file for one unknown number: SCIEX, when every scan block of the `.wiff.scan` carries a block version above 3 (case S2: `err.file.wiff`, "scan block version 4"; one such block alone is already skipped and counted, case S1); Agilent, when `MSScan.xsd` gives one field a type mzLab does not know (case A1: `err.file.agilent`, "field ... has the unknown type"), although the record length is in the file; Bruker, when `TimsCompressionType` is a value it does not know (case B1: `err.file.brukerDamaged` "unknown compression type", and only after the conversion had run for minutes), while a newer `SchemaVersionMajor` is read with no word at all (case B3). Apply the rule of RAW-VERSION-NEAREST to them.

**Read first.** `docs/coda/prompt/RAW-VERSION-NEAREST.md` and its PR (same rule, same warning and report fields), `crates/mzlab-core/src/wiff/scan.rs` (`head`, `Cause::Version`, `Tally::check`), `crates/mzlab-core/src/agilent/scan.rs` (`Layout::from_xsd`, `Kind::of_xsd`), `crates/mzlab-lettori/src/bruker/block.rs` and `tdf.rs`.

**Do.**
1. SCIEX: a scan block of version v > 3 is read with the v = 3 head plus the extra ranges the length allows (the head length grows by 32 bytes per range: `12 + 32 * v`), then checked (point count fills the block, m/z inside the method's mass range, ascending). Passed: kept, with `warn.wiff.versionGuessed`; failed: today's damaged block.
2. Agilent: an unknown field type whose size can be derived (record length from `MSScan.bin` minus the known fields, one unknown field) is skipped by its size with a note; two or more unknown fields, or no derivable size, keep today's error naming them.
3. Bruker: an unknown `TimsCompressionType` or a newer schema major version: try the known decoders on the first frames with the frame block's own checks (block length, scan count, peak count); a decoder that passes is used with the warning, none passing gives the precise error. Extra tables and columns are ignored (they are today: study case B2). A schema major version above any seen gives the guessed-version warning; an unknown compression is detected at open, not at the first frame.
4. Tests with synthetic files of each family patched the same way; same bytes in site, app and CLI.

**Done means.** Cases S2 and A1 of the study (rebuilt in a temp folder) open with their spectra and the guessed-version warning, or give an error naming the failed check. `python3 tools/pre_pr.py` green.

**Out of scope.** Thermo (RAW-VERSION-NEAREST). Decoding real new layouts without a donated file.

**Follow-ups.** Closing step of the brief.
