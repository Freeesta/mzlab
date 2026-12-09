Read docs/coda/BRIEF.md.

# TLS-PROVIDER-DEPRECATED: replace the deprecated TLS provider call

**Goal.** `crates/mzlab-cli/src/normative/fetch.rs` calls the deprecated `ring::default_provider` of rustls (compiler warning today, removal later). Prudent option (declare it): keep the same crypto backend through its current, non-deprecated API; if that is not possible, pick the backend rustls recommends and say why. Proposed by PR 4384.

**Read first.** `crates/mzlab-cli/src/normative/fetch.rs`, its `Cargo.toml`, `docs/agenti/optimizations-tried.md` (binary size rows).

**Done means.** `cargo check --workspace --all-targets` shows no deprecation for it; the fetch tests pass; CLI binary size before and after in the PR. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
