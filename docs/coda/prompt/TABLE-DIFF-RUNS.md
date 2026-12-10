Read docs/coda/BRIEF.md.

# TABLE-DIFF-RUNS: what changed between two feature tables

**Goal.** Given two feature tables built from the same files (two parameter sets, or two mzLab versions), list what changed row by row: `gained`, `lost`, `split` (one row of A is two or more of B), `merged`, `moved` (same row, RT or m/z shifted beyond the tolerance), `blank_changed` (a row kept in one and dropped or flagged by the blank rule in the other), with the counts of each and, for kept rows, the area change.

**Why.** After a parameter change the user sees 7,600 rows instead of 8,400 and cannot tell which went. `table compare` reads one table against its reference sample, not two runs. Idea 2b of `docs/studies/CROSS_FIELD_IDEAS_2026_12.md`. Run on a few chosen files (a blank, a QC, a sample) it is also the quick check before a full run.

**Read first.** `docs/agenti/mzfeat-table.md`, `docs/agenti/high-resolution-statistics.md` (`table compare`), `docs/agenti/estimate.md`.

**Scope.**
- Rust: match rows of A and B by m/z (ppm, with a Da floor) and RT tolerance, both `--set` parameters with defaults printed; one-to-many matches are `split` or `merged`, never an arbitrary pick; every row of both tables lands in exactly one class. The output names the parameters that differ between the two tables when their provenance holds them. Refuse with a clear `err.*` key when the two tables come from different file sets (compare SHA-256), unless `--set allow_other_files=1`.
- CLI: `table diff A B` with `--json` (new schema `tablediff/1`), CSV, distinct exit codes, agent catalogs. Site and app: the same route; an entry "Compare with another table" in the feature table view that lists the classes with counts and filters the table to one class; text through `lang/` keys.
- Parity test on two synthetic tables that hold one case of each class.

**Done means.** Each class is found on the synthetic pair, same bytes in site, app and CLI; `commands --find "table diff"` reaches it; `.wasm` growth inside the per-PR rule; `python3 tools/pre_pr.py` green.

**Out of scope.** A live preview while a parameter moves; an overlay of the two traces (follow-up if wanted); changing either table.

**Follow-ups.** Closing step of the brief.
