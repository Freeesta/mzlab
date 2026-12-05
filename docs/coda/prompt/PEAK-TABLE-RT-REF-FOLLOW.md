Read docs/coda/BRIEF.md.

# PEAK-TABLE-RT-REF-FOLLOW: applied windows start from each sample's own RT reference shift

**Goal.** With `peak table --rt-ref`, a window with `follow` applied to another sample starts at the source's edges moved by (target shift - source shift) before the apex search, so `shift_min` and `found_shift` measure only what the reference did not explain.

**Why.** `manint_rtref::windows_text` moves each window by the shift of its own sample; `manint_follow::followers` then applies a `follow` window to the other samples from that moved place, so a target that drifted the other way relies on the apex search alone (and `--max-shift` may refuse it as `too_far`).

**Read first.** `docs/agenti/transitions.md` (internal RT reference, where a window falls), `crates/mzlab-core/src/manint_rtref.rs`, `crates/mzlab-core/src/manint_follow.rs`.

**Done means.** The same bytes in the site (`manTable` of `rust-worker.js`), the app (`table_any`) and the CLI, pinned by `tests/test_manint_rtref_wasm.py` with a `follow` window; without `--rt-ref` no byte changes; `--shifts` gives the same edges. Synthetic data only.

**Out of scope.** Windows without `follow` (already moved), `trace xic` and `quant targets`.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
