Read docs/coda/BRIEF.md.

# ARCHIVE-PACK-CLI: one archive per analysis, readable without mzLab

**Goal.** From a finished `flow run` folder the CLI writes ONE deterministic ZIP that a person can read in twenty years without mzLab: every input as indexed mzML (written the best way the writer can: indexed, complete metadata), the feature tables as CSV and mzTab-M, `prov.json`, the `mzrun/2` record when present, the JSON schemas of every saved format inside it, a `MANIFEST.sha256` (one line per file) and a plain-text `README.txt` (English) that says what each file is, which open standard it follows and how to check the hashes with common tools. `--json` answers with `archive/1` (paths, sizes, SHA-256, what was left out and why); `--dry-run` lists without writing.

**Why.** Owner decision of 6 Dec 2026 (permacomputing principle "build on solid ground": long-term readability), for theses and papers. The owner chose CLI ONLY: no site or app counterpart. This is an owner waiver of the parity rule; say so in the PR body.

**Read first.** `docs/agenti/cli-flow.md`, `docs/agenti/file-pack.md` (ZIP writer, ZIP64, `pack/1`), `docs/agenti/export-data.md` (`zip.rs`), `docs/agenti/mzrun.md`, `docs/agenti/cli-convert.md` (indexed mzML), `docs/agenti/cli-agenti.md`.

**Already on main (re-check before coding).** `file pack`, `file convert`, mzTab-M export, `flow record`, `flow verify`, `docs/schemi/`. Reuse them; write no second ZIP or mzML writer.

**Catalog.** The compact `commands --json` guard (34,000 B) is nearly full and is never raised. Prefer a flag or subcommand of an existing command over a new top-level one and keep summaries whole; if it cannot fit, stop and say so in the PR (the row stays blocked on CATALOG-CAP-DRIFT).

**Done means.** 1. Same run folder = byte-identical ZIP (fixed timestamps and order), tested. 2. Distinct exit codes pinned in a test; data on stdout, progress on stderr; a schema `archive-1.json` next to the other schemas. 3. A test unzips the archive with Python's `zipfile` alone, checks every hash of `MANIFEST.sha256` and validates each mzML index offset. 4. Synthetic data only. 5. Listed in the agent catalogs, task words in `related.rs`, a help example.

**Out of scope.** Site and app (owner waiver); the original vendor files (only an opt-in flag, off by default, if the catalog allows).

**Follow-ups.** Closing step of the brief.
