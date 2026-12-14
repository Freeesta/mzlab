Read docs/coda/BRIEF.md.

# NA-CELL-SNR: per-cell S/N in the aligned CSV

**Goal.** Give every cell of the aligned table an S/N beside its state, in the `.mzfeat` store and in the aligned CSV, behind an opt-in step parameter.

**Why.** `na_state` (done) separates `na` from `absent`, but a reader still cannot tell a clean peak from a marginal one in the CSV.

**Owner's yes (9 Dec 2026).** The `.mzfeat` table store gets the per-cell column: bump the format version and keep older files readable.

**Read first.** `docs/agenti/value-states.md`, `docs/agenti/mzfeat-table.md`, `crates/mzlab-feat/src/export.rs`, `crates/mzlab-feat/src/store/`.

**Done means.** Default bytes of every output unchanged, pinned by a test; parity site=app=CLI byte for byte; schema, catalog and docs line; the entry point for an agent (see the brief).

**Out of scope.** The peak-shape gates (the `SHAPE-GATES-*` tasks in GitHub Issues).

**Follow-ups.** Reference the issue and list this ID in the PR as described in the brief. Track concrete follow-ups in GitHub Issues.
