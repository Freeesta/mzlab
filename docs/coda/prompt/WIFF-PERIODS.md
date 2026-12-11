Read docs/coda/BRIEF.md.

# WIFF-PERIODS: read SCIEX methods with several periods

**Goal.** A method with more than one period (`Period1`, `Period2`, ...) is refused with `err.file.wiffPeriods` (`one_period` in `crates/mzlab-core/src/wiff/mod.rs`, `extended::refine`). Read every period.

**Why.** External audit of 10 Dec 2026, claim true on main: only `Period0` is read. The index id already says `period=1`.

**Read first.** `wiff/mod.rs` (`experiments`, `period_count`), `wiff/extended.rs`, `wiff/idx.rs` (`place`), `docs/agenti/wiff-full-spec.md`, `wiff-variants.md`.

**Blocked on.** A real multi-period `.wiff` with its msconvert mzML, or at least the layout of the period streams from one (owner's Mac, `WIFF-HEADERS-REF-PUBLIC`). Do not guess the layout from the audit text.

**Do.** One experiment list per period, cycle numbers mapped per period in `idx::place`, ids `period=N`; a method with one period keeps identical bytes.

**Done means.** A multi-period file reads like msconvert (spectrum count, ids, RT); single-period `.mzidx` unchanged (SHA-256); synthetic fixture with two periods in `tools/wiff_riferimento.py`; parity test; `pre_pr.py` green.

**Out of scope.** TOF blocks (WIFF-TOF-READ), IDA precursors (WIFF-IDA-PRECURSOR).

**Follow-ups.** Closing step of the brief.
