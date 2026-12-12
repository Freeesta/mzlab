Read docs/coda/BRIEF.md.

# POLARITY-MIXED-MASSACC: mass accuracy on polarity-switching files

**Goal.** `massacc` fits one calibration model per polarity, and DIA windows are grouped per polarity on a switching file (`crates/mzlab-feat/src/massacc/measure.rs`, `dia.rs`, `nature.rs`). The detect error for mixed polarity is already done (PR 4450).

**Read first.** The three files above and the massacc area file under `docs/agenti/`.

**Done means.** Synthetic switching mzML tests (built with `MzmlWriter`) show one model per polarity and per-polarity DIA groups; the site, the app and the CLI give the same bytes (parity test). `python3 tools/pre_pr.py` green.

**Out of scope.** The lock-mass source (row MASSACC-LOCK-INDEX).

**Follow-ups.** Closing step of the brief.
