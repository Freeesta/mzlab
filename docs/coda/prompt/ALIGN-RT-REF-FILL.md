Read docs/coda/BRIEF.md.

# ALIGN-RT-REF-FILL: the gap filling and the RT range follow the alignment's internal reference

**Goal.** With `rt_ref` of `features.align` on, the gap filling (`gapfill::expected_window` without a usable map, the peak finder of `untargeted::flow_align`) looks for a row in file k at the row RT plus that file's shift, and `rt_range:min/max` of the row (`rowmeta`, today the median of the files' own limits) is written in the reference frame like the row RT.

**Why.** `rtref_align.rs` (ALIGN-RT-REF) moves only the RT the grouping reads, as `rt_warp` does: a shift above the 0.5 min spread of the `rtmap` anchors leaves the fill windows on the other files' RT, and a merged row can show an RT outside its own range.

**Read first.** `docs/agenti/mzfeat-broad.md` (RT correction and alignment, `rtref_align.rs`), `crates/mzlab-feat/src/rtref_align.rs`, `gapfill.rs`, `rowmeta.rs`, `untargeted/flow_align.rs`.

**Done means.** Same parity as ALIGN-RT-REF (`tests/test_feat_wasm.py::test_the_rt_reference_gives_the_same_bytes_native_and_in_node`, `crates/mzlab-cli/tests/features_rt_ref_cli.rs`) with a synthetic series whose shift is above 0.5 min: the filled cells are found at the file's own RT and the range holds the row RT. Without `rt_ref` no byte changes (opt-in: only outputs of `rt_ref` runs move).

**Out of scope.** The slabs path (ALIGN-RT-REF-SLABS); `rt_warp`.

**Follow-ups.** Closing step of the brief.
