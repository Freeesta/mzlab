Read docs/coda/BRIEF.md.

# NEUTRAL-LOSS-PAIRS

**Goal.** Losses that are the sum of two plausible closed-shell losses count as plausible.

**Why.** `plausible_loss` (`crates/mzlab-feat/src/attributio/review/purity.rs`) needs RDBE >= -0.5; a pair of saturated neutrals has RDBE -1 (run: H2O+NH3 35.037, 2 HF 40.012, 2 NH3 34.053 are false; 2 H2O passes only through another formula). The spectrum is then marked chimeric. Found by the external HRMS audits of December 2026 (`docs/studies/HRMS_AUDIT_2026_12.md`).

**Read first.** `crates/mzlab-feat/src/attributio/review/purity.rs` (`loss_table`, `impossible_losses`), its tests, `docs/agenti/attributio.md`.

**Scope.**
- The table also holds sums of two entries of RDBE >= -0.5 (each <= 60 Da); the note names the pair.
- Test: the three losses above are plausible; 4.03 (H4) stays implausible.

**Done means.** test passes; parity of the attributio route. `python3 tools/pre_pr.py` green.

**Out of scope.** The other audit rows; changing defaults not named here.

**Follow-ups.** Closing step of the brief.
