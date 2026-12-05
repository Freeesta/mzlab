Read docs/coda/BRIEF.md.

# ALIGN-RT-REF-SLABS: the alignment's internal reference in a series aligned in slabs

**Goal.** `rt_ref` of `features.align` applied when the series is too large to align in memory (`slabs::align_inner`, `Via::Slabs`, ion and family mode), with the same table as the in-memory path where both can run.

**Why.** ALIGN-RT-REF measures the shift of every file there too but only reports it (choice `rt_ref` `skipped`): the slabs read the stored features through `Stored` (`slabs::read_want`, `lrscreen_offset::Shifted`), which shifts m/z but not RT.

**Read first.** `docs/agenti/mzfeat-broad.md` (RT correction and alignment, `rtref_align.rs`), `crates/mzlab-feat/src/slabs.rs`, `lrscreen_offset.rs` (the m/z pattern to follow), `rtref_align.rs`.

**Done means.** A test that forces the slab route (small `MemBudget`) on the `tools/lr_synthetic.py --rt-series` files and gets the rows of the in-memory run; the wasm parity of ALIGN-RT-REF extended to that route; the `skipped` choice gone. Without `rt_ref` no byte changes. `slabs.rs` stays under 500 lines (move code out).

**Out of scope.** The gap filling itself: it already follows `rtref_align::applied` (fill windows, peak finder, `rt_range`); `skip_in_slabs` clears the shifts so nothing moves there today, so once the slabs apply them stop clearing.

**Follow-ups.** Closing step of the brief.
