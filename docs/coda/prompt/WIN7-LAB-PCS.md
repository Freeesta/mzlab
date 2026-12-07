Read docs/coda/BRIEF.md.

# WIN7-LAB-PCS: whether mzLab should reach Windows 7/8.1 instrument PCs

**Goal.** Decide with the owner, then (if yes) build `mzlab-cli` for the tier-3 target `x86_64-win7-windows-msvc` (nightly, `-Zbuild-std`) on demand and test it on Windows 7 in a VM.

**Why.** `docs/agenti/requirements.md`: Windows 7/8.1 is below every floor (Rust's Windows target is 10+, the last WebView2 is 109, the last browsers are Chrome 109 and Firefox ESR 115, under the site's 111/121). Only a CLI is possible there; a tier-3 target has no guarantees and needs a nightly toolchain.

**Read first.** `docs/agenti/requirements.md`, `docs/agenti/release.md`, Rust platform support page of the `x86_64-win7-windows-msvc` target.

**Done means.** The owner's answer recorded in `requirements.md`; if yes, a manual workflow that builds and smoke-tests the binary, never a required check.

**Out of scope.** The desktop app and the site on Windows 7 (no route exists).

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
