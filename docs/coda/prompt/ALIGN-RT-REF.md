Read docs/coda/BRIEF.md.

# ALIGN-RT-REF: an internal-reference RT shift before the features alignment

**Goal.** An opt-in parameter of the `features` alignment (CLI `features --rt-ref MZ@RT[:S]`, Flow step `features.align`) that shifts the RT of every feature of a file by the shift its reference ion gives before files are aligned.

**Why.** `trace xic --rt-ref` and `quant.targets` `rt_ref` follow an internal reference (`mzlab_core::rtref`); the alignment still uses only its whole-run warp (`rtwarp.rs`, `rtmap.rs`).

**Read first.** `docs/agenti/mzfeat-broad.md` (RT correction and alignment), `crates/mzlab-core/src/rtref.rs`, `crates/mzlab-feat/src/rtwarp.rs`; `grep -n 'align' docs/agenti/INDICE.md`, then only that area file.

**Done means.** The function in the site (`.wasm` + OPFS), the app and the CLI with a byte-for-byte parity test (the wasm leg fails, not skips, in CI), `--json` with stable keys, the shift and the `rt_ref` evidence of each file in the output, the log and on stderr, a test that the entry point is found (`commands --find`). Opt-in: no existing output byte changes. Synthetic data only.

**Out of scope.** `quant.targets` and `trace xic` (already done); changing the warp itself.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
