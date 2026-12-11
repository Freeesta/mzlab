Read docs/coda/BRIEF.md.

# ITALIAN-RULE-KEYS: English keys origin and to_calibrate in the fragment-rule file

**Goal.** The fragment-rule data file and its reader use English keys `origin` and `to_calibrate`; the reader still accepts the old ones `origine` and `da_calibrare`.

**Read first.** `crates/mzlab-core/src/msngraph/rules.rs` (about line 253), `crates/mzlab-core/data/fragrules-1.json`, `docs/schemi/fragrules-1.json`.

**Done means.** File, schema and tests updated; the check that lists the allowed keys knows both; `python3 tools/pre_pr.py` green.

**Out of scope.** Other keys. Candidates for a later row: `origine` in the `.idx.json` of the folder library (`mzlab/web/libreria-cartella.js`).

**Follow-ups.** Closing step of the brief.
