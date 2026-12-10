Read docs/coda/BRIEF.md.

# APP-QUIT-REAL-APPIMAGE: prove install-at-close on a real AppImage

**Goal.** An e2e variant of `crates/mzlab-desktop/tests/e2e_selfupdate.py`: with the switch on and a kept download of a signed fake update, closing the window installs it; a reopen shows the new version and confirms it; a second case with a new version that never confirms ends on the previous version with `rolled.json`.

**Why.** APP-UPDATE-ON-QUIT was proved only with unit tests and a fake runner (no real window).

**Scope.** Test only, plus any bug it finds. Linux AppImage in CI; say which platforms stay untested.

**Read first.** `selfupdate_quit.rs`, `selfupdate_app.rs` (`guard_mode`, `arm_guard`), the existing `e2e_selfupdate.py` harness (test endpoint `MZLAB_SELFUPDATE_TEST_ENDPOINT`), `docs/agenti/rust-desktop-selfupdate.md`.

**Done means.** The new e2e is a step of the desktop CI job; `python3 tools/pre_pr.py` green.

**Out of scope.** Changing the default.

**Follow-ups.** Closing step of the brief.
