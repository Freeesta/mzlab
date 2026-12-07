Read docs/coda/BRIEF.md.

# ARCHIVE-VENDOR-OPTIN: the vendor files and gzip mzML in `flow archive`, on request

**Goal.** `flow archive` (`docs/agenti/archive.md`) stores every input as indexed mzML; the original vendor files (`.wiff` + `.wiff.scan`, `.D`, `.raw`, ...) are left out. Add ONE opt-in flag, off by default, that also stores them under `inputs/vendor/` with their bytes, hashes and a README line naming the format and its maker. Also archive an `.mzML.gz` input: today `file convert` refuses it (`err.file.alreadyMzml`) and it is left out as `input.convert`; decompress it and give it an index with `mzmlwrite::reindex` like a plain mzML.

**Why.** ARCHIVE-PACK-CLI follow-up (owner decision of 6 Dec 2026, long-term readability; CLI only by owner waiver). The vendor file is the true original; the mzML is the readable copy.

**Read first.** `docs/agenti/archive.md`, `docs/agenti/file-pack.md`, `docs/agenti/cli-agenti.md`, `crates/mzlab-cli/src/archive_gather.rs`.

**Catalog.** The compact `commands --json` guard (34,000 B) is never raised and summaries are never shortened: if the flag does not fit, stop and say so in the PR (the row stays blocked on CATALOG-CAP-DRIFT). The `.mzML.gz` half needs no flag and can land alone.

**Done means.** 1. Without the flag, the bytes of every existing archive are unchanged (test). 2. With it, the vendor files are in the ZIP and in `MANIFEST.sha256`, and `archive/1` lists them with kind `vendor` (schema updated). 3. A gzip mzML input comes out as indexed mzML (offsets checked by `tests/test_flow_archive.py`). 4. Synthetic data only.

**Out of scope.** Site and app (owner waiver).

**Follow-ups.** Closing step of the brief.
