Read docs/coda/BRIEF.md.

# TRACE-XIC-N: `--n` for `trace xic`

**Goal.** `trace xic` (one ion, `trace-set/1` for many, `--sweep`) takes the `--n N` of `trace chrom`: at most about 2N points per trace, the lowest and highest of N equal intervals after `--rt`, logged in `evidence.thinning` (points kept and dropped) and on the standard error.

**Why.** Follow-up of BIG-ANSWERS: `trace chrom --n` now thins every channel (`trace_cmd::render_thin`, `mzlab_core::analog::reduce_minmax_indices`), but `trace xic` has no `--n`, so one XIC of a long full-scan run is as big as an SRM trace was. BIG-ANSWERS added no flag because the catalog had no room.

**Read first.** `crates/mzlab-cli/src/trace_cmd.rs` (`render_thin`), `crates/mzlab-cli/src/trace_xic.rs`, `crates/mzlab-cli/src/trace_thin_tests.rs`; `docs/agenti/cli-catalog.md` for the flag entry and the size guards.

**Done means.** `--n` on `trace xic` for JSON, CSV and `trace-set/1` (the `ions` column thinned with the same indices); no bytes change without `--n`; tests pin the sizes and the log; catalog guards untouched (fit the flag in the room there is). `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** A default cap (TRACE-DEFAULT-CAP).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body.
