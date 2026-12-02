Read docs/coda/BRIEF.md.

# CENTROID-WRAP-WASM-TWIN: The site twin of the centroided DAD map test

**Goal.** A browser (OPFS) test attaches the synthetic `dadmetodo.wiff` of `tools/wiff_riferimento.py` with centroids on and off and expects the same DAD map JSON; it fails, not skips, in CI.

**Why.** `crates/mzlab-desktop/tests/dad.rs` pins the app leg of the `Centroidato` forwarding; the site leg runs the same wrapper from `mzlab-core` (`crates/mzlab-wasm/src/natives.rs`) but has no test of its own.

**Read first.** `tests_e2e/e2e_dad_integra.py` (loads a synthetic wiff pair); `docs/agenti/test.md`.

**Done means.** The test fails on `origin/main` before the forwarding fix is reverted in a scratch run, passes now; no catalog or wasm cap change.

**Out of scope.** The centroiding parameters and the app leg.

**Follow-ups.** Closing step of the brief.
