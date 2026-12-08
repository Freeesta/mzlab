Read docs/coda/BRIEF.md.

# INDEX-KEEP-NATIVE: Keep the indexes of vendor samples between runs

**Goal.** The desktop app keeps the index of an mzML between runs (`kept.rs`, PR 4239) and takes it back when `Index::built_from` says it belongs to the file. Samples of a maker's file (`.raw`, `.wiff` + `.wiff.scan`, `.D`) are still built at every run (2.5 s for an Orbitrap `.raw` of about 90 MB on 4 vCPU), because their index has no single source file to check. Give the note of such an index what identifies the dataset (members with size and date as `Store::same_nat` compares them, sample key, centroid choice, a probe of each member) and take the kept index back on a match.

**Read first.** `docs/agenti/rust-desktop.md` (Indexes kept between runs, Native samples, The same dataset again), `crates/mzlab-desktop/src/kept.rs`, `idxbuild_nat.rs`, `rpc_nat.rs` (`natsame`).

**Done means.** (1) A kept index of a vendor sample is reused only when every member is unchanged and the sample, centroid choice, engine version and budget match; the answer carries the same `missing` and `cause` as a build. (2) Tests with the synthetic `.raw`, `.wiff` pair and `.D` folder: reuse, one member changed, another sample of the same file. (3) One row in `measurements-speed.md`.

**Out of scope.** The CLI cache; the site.

**Follow-ups.** Closing step of the brief.
