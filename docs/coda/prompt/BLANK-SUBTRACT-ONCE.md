Read docs/coda/BRIEF.md.

# BLANK-SUBTRACT-ONCE

**Goal.** The subtracted view shows sample minus the blank level; `fold` stays the threshold of the rule.

**Why.** `blank_subtract.rs` shows `max(0, value - fold x blank)`: with fold 5 a sample at 6 blanks keeps 1/5 of its net signal, ratios between samples change. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/blank_subtract.rs`, `filters_blank.rs`, `docs/agenti/mzfeat-table.md`, `mzlab/web/bianco.js`.

**Scope.**
- Subtract 1 x level; the rule still drops rows under `fold` x level.
- Test: blank 10 000, samples 60 000 and 120 000, fold 5: 50 000 and 110 000.

**Done means.** test passes; parity; doc line updated. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
