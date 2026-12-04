Read docs/coda/BRIEF.md.

# PEAK-TABLE-RT-REF: the internal RT reference for the fixed windows of peak table

**Goal.** `peak table FILE... --windows PATH --rt-ref MZ@RT[:S]` moves the windows of each file by the shift its reference ion gives.

**Why.** `trace xic --rt-ref` writes a trace in the frame of an internal reference (`mzlab_core::rtref`, `api/xic?rtref=`, `api/rtref`); the fixed windows of `peak table` still sit where they were written when the run drifts.

**Read first.** `docs/agenti/data-channels.md` (`--rt-ref`), `crates/mzlab-core/src/rtref.rs`, `crates/mzlab-cli/src/trace_xic_rtref.rs`; `grep -n 'peak table' docs/agenti/INDICE.md`, then only that area file.

**Done means.** The function in the site (`.wasm` + OPFS), the app and the CLI with a byte-for-byte parity test (the wasm leg fails, not skips, in CI), `--json` with stable keys, the shift and the `rt_ref` evidence of each file in the output and on stderr, a test that the entry point is found (`commands --find`). Opt-in: no existing output byte changes. Synthetic data only.

**Out of scope.** `quant.targets` and `trace xic` (already done).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
