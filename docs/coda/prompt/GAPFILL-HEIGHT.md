Read docs/coda/BRIEF.md.

# GAPFILL-HEIGHT

**Goal.** A gap-filled cell carries the height of what was integrated.

**Why.** `gapfill::fill_apply` (`crates/mzlab-feat/src/gapfill.rs`) writes `area` and `CELL_FILLED` but not `height`; a blank rule on `height` (`filters_blank.rs`) then reads a filled blank as 0 and keeps a blank contaminant. The ADAP gap filler already writes a height. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/gapfill.rs`, `series.rs` (callers), `filters_blank.rs` (`value`), `docs/agenti/mzfeat-table.md`.

**Scope.**
- `fill_find` returns the apex height with the area; `fill_apply` writes it.
- Test: blank cell filled at height just under the detection floor, `quantity=height`, `fold` 3: the row is dropped.

**Done means.** test passes; parity site, app, CLI; changed fixtures listed. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
