Read docs/coda/BRIEF.md.

# TRACE-DEFAULT-CAP: a default point cap for every trace

**Goal.** Owner's yes (9 Dec 2026): `trace chrom` (and `trace xic`) thins a trace above a default number of points even without `--n`, logged in `evidence.thinning`, with a way to ask for the whole trace.

**Why.** Follow-up of BIG-ANSWERS: an SRM channel of 20,000 points is about 250 KB. BIG-ANSWERS made `--n` thin every trace and added a stderr hint above 5,000 points, but kept the default answer whole, because a default cap changes the bytes of `trace chrom` without an opt-in (scripts and `peak` pipes read every point).

**Read first.** `crates/mzlab-cli/src/trace_cmd.rs` (`render_thin`, `thinning_note`, `BIG_TRACE`), `crates/mzlab-cli/src/trace_thin_tests.rs`, `docs/agenti/cli-agenti.md`.

**Done means.** A default point cap printed in the output, a flag that gives the whole trace, the log; tests pin both answers. `python3 tools/controlla_coda.py` and `python3 tools/pre_pr.py` green.

**Out of scope.** Thinning inside the page routes.

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
