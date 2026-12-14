Read docs/coda/BRIEF.md.

**Goal.** A SCIEX `.wiff` or a Shimadzu `.lcd`/`.qgd` copy cut short is refused today (`err.file.wiffTruncated`, `err.file.cutShort`) because the OLE2 compound file needs sectors past the cut. Owner's rule (11 Dec 2026): open with what can be read. Find out whether the streams the reader needs (SCIEX: sample and method tables in the `.wiff`; Shimadzu: `Mass Raw Data` streams) can be followed sector by sector up to the cut when the FAT/DIFAT sectors are before it, and open the scans whose data is whole.

**Read first.** `crates/mzlab-core/src/ole.rs`, `crates/mzlab-core/src/wiff/container.rs`, the Shimadzu reader; public files `dati/formati/sciex/wiff/qtrap5500_mrm_PXD001506`, `dati/formati/shimadzu/lcms2020_MTBLS1960`, `gcms_qgd_zenodo8312045` (mzlab-dati). Measure with cuts at 30/70/95 % as in the READ-PARTIAL-ALL PR table.

**Do.** Where the FAT is whole and the directory is readable, read each stream's chain up to the first sector past the end; give the reader the whole records, count the rest with `Losses` (`warn.file.truncated`), exit 3 on convert. Where the FAT or directory itself is cut, keep the clear error (with the size and the bytes needed). Synthetic cut OLE tests, parity site/app/CLI.

**Done means.** Report only anonymized pass or fail outcomes by format and cut percentage. Keep file names, byte counts and raw errors local. Test exact sizes on synthetic fixtures only. Each cut opens partially with a warning or fails with a precise reason. Run `python3 tools/pre_pr.py`.

**Out of scope.** Recovering files without a readable directory.

**Follow-ups.** Closing step of the brief.
