Read docs/coda/BRIEF.md.

# NA-CELL-SNR: per-cell S/N in the aligned CSV

**Goal.** Give every cell of the aligned table an S/N beside its state, in the `.mzfeat` store and in the aligned CSV, behind an opt-in step parameter.

**Why.** `na_state` (done) separates `na` from `absent`, but a reader still cannot tell a clean peak from a marginal one in the CSV.

**Owner decision needed.** Whether the `.mzfeat` table store gets a new per-cell column; it changes the format (version, older readers).

**Read first.** `docs/agenti/value-states.md`, `docs/agenti/mzfeat-table.md`, `crates/mzlab-feat/src/export.rs`, `crates/mzlab-feat/src/store/`.

**Done means.** Default bytes of every output unchanged, pinned by a test; parity site=app=CLI byte for byte; schema, catalog and docs line; the entry point for an agent (see the brief).

**Out of scope.** The peak-shape gates (the `SHAPE-GATES-*` rows of `docs/coda/CODA.md`).

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
