Read docs/coda/BRIEF.md.

# APP-OPEN-ENTRY: the list row of a vendor sample appears as soon as its index is ready

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). Measured on the owner's Mac by the chat of PR 4502: after the index of a 1.6 GB `.raw` is built (3.1 s warm), `lr_entry` takes another 1.3 s before the row of the list is complete. `lr_entry` (`crates/mzlab-desktop/src/rpc_lr.rs`) opens the index, opens the source and calls `mzlab_core::lr::file_entry`. Find what those 1.3 s are (a second read of the scan table, a walk of the source, the chromatogram list, a hash) and remove it: everything the row shows is in the index that was just written.

**Read first.** `crates/mzlab-desktop/src/rpc_lr.rs` (`lr_entry`, `native_entry`), `crates/mzlab-desktop/src/rpc.rs` (`open_lr`, `open_index_file`), `crates/mzlab-core/src/lr.rs` (`file_entry`), `crates/mzlab-core/src/routes_open.rs`, the site's twin of the same call in `crates/mzlab-wasm/`, `docs/agenti/mzidx.md`.

**Measures.** A bench in `crates/mzlab-desktop/examples/` that registers a synthetic vendor sample of at least 500 MB (made-up reader or a synthetic file a reader opens), builds its index and times `lr_entry` alone, split by step; before and after in the PR body and one row in `docs/agenti/measurements-speed.md`.

**Done means.** `lr_entry` of a vendor sample with a fresh index under 0.1 s on the bench; the entry JSON unchanged byte for byte (app against site, existing tests plus one that pins it for a vendor sample); mzML rows not slower. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
