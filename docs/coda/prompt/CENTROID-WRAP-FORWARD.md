Read docs/coda/BRIEF.md.

# CENTROID-WRAP-FORWARD: The centroiding reader wrapper forwards every reader method

**Goal.** `Centroidato` (the wrapper that reduces profile scans to centroids) forwards every method of the `Reader` trait, so a sample attached with centroids keeps its DAD data and its loss notices.

**Why.** The wrapper silently answers "none" for the optical detector and for the unindexed-section and not-carried notices: data and warnings disappear on the site and in the app when centroiding is on.

**Read first.** `docs/agenti/extending.md` (reader contract); `crates/mzlab-core/src/readers_centroids.rs`, `readers.rs:236-310`; the wrappers that do it right (`Finished` in `readers_finite.rs`, `SrmFromScans` in `crates/mzlab-lettori/src/srm.rs`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Read in the code, not reproduced.
- `readers_centroids.rs:104-170`: the impl has no `dad_map`, `dad_spectrum`, `dad_wavelength`, `dad_propose`, `dad_data`, `not_carried`, `unindexed`, `listing`, `variant`, `scan_profile`; the trait defaults (`readers.rs:252-308`) return none or empty.
- Used by `crates/mzlab-wasm/src/natives.rs:161,367,405`, `crates/mzlab-desktop/src/natives.rs:43`, `idxbuild_nat.rs:22`. Then `itemroutes.rs:163-183` (`pda_map`, `pda_dad`) get `Ok(None)` and end in `err.pda.none`; `conv.rs:99` and `unindexed()` report nothing.
- Not affected: `mzlab-cli file convert --peaks mzlab` does not use the wrapper (checked on the synthetic `dadmetodo.wiff` of `tools/wiff_riferimento.py`). Every desktop test attaches with `"centroid": false`.

**Done means.** 1. First the failing test: `crates/mzlab-desktop/tests/dad.rs` on `dadmetodo.wiff` attached with `"centroid": true` expects the same DAD map JSON as with `false`, and a wasm twin (failing, not skipping, in CI). If it passes today, say why in the PR body and close the row as obsolete. 2. Forward every method; add a guard test that lists the trait methods and fails when a wrapper misses one (so a new method cannot be forgotten again). 3. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`motore`: 2,400,225 of 2,450,000 B.)

**Out of scope.** The centroiding parameters; `SrmFromScans` speed (THERMO-PARENT-LOOKUP).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
