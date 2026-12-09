Read docs/coda/BRIEF.md.

# FILES-AT-500: room in the Rust files that sit at the 500-line cap

**Goal.** About 50 Rust files are within 10 lines of the 500-line cap (`mzlab-cli/src/lib.rs`, `flow_base.rs`, `flow_live.rs`, `flow_pace.rs`, `mzlab-core/src/spechead.rs`, `flow/sched.rs`, `manint.rs`, `mzlab-desktop/src/rpc.rs`, `store.rs` and others), so every change there first squeezes lines. Split the most touched ones by area into sibling modules, no behaviour change. Proposed by PR 4384.

**Read first.** `tools/controlla.py`, `.claude/rules/rust.md`.

**Done means.** one area per commit; the listed files under 450 lines; no test changed; `.wasm` sizes read from the CI line and stated (they must not grow). `python3 tools/pre_pr.py` green.

**Out of scope.** Changing logic; files under 480 lines.

**Follow-ups.** Closing step of the brief.
