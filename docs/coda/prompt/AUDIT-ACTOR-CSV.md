Read docs/coda/BRIEF.md.

# AUDIT-ACTOR-CSV: Who made each feature decision

**Goal.** `feature_decisions.csv` carries `actor` (`user`, `auto`, `agent`) on every row the program writes; an `agent` row is refused (an `err.*` key, listed) when the last row of that feature is the user's.

**Why.** mzflow study row 14 (`docs/studies/MZFLOW_STUDY.md` §5, §6). The owner accepted (26 Nov) that the bytes of saved decision files change; old files stay readable (no `actor` = `user`, `decided_by = auto` = `auto`).

**Read first.** `review/save.rs` (`decision_text`), `review/auto2b.rs`, `readers/feature_decisions.rs` (500-line limit: split first), `tools/attributio_reference.py`, the `tp.review` pattern (`interp/review.rs`, `tpdec/2`, `err.flow.review.user_decision`).

**Already on main (checked 4 Dec).** `decided_by` exists; `auto` rows; the Banco save has wasm and desktop routes but no CLI route.

**Done means.** 1. The column and refusal in Rust and the Python reference. 2. A CLI route for the Banco save with `--json`. 3. Site, app and CLI the same bytes.

**Out of scope.** Rewriting old files.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
