Read docs/coda/BRIEF.md.

# SELFUPDATE-MAC-WIN-E2E: Test the app's self-update on macOS and Windows

**Goal.** `crates/mzlab-desktop/tests/e2e_selfupdate.py` runs the real self-update (forged, good, broken) only on the Linux AppImage. Run the same three cases on macOS (`.app` from `.app.tar.gz`) and Windows (NSIS passive installer, which restarts the app) in the nightly build of `desktop.yml`, with the throwaway key the job already makes.

**Read first.** `docs/agenti/rust-desktop-selfupdate.md`, `crates/mzlab-desktop/src/selfupdate.rs`, `src/selfupdate_app.rs`, `.github/workflows/desktop.yml`.

**Done means.** (1) The test drives the app without tauri-driver where there is none (macOS): `MZLAB_SELFUPDATE_TEST_ENDPOINT` plus a way to start the install that only a test build has, or the page via the app's own automation. (2) Windows: the watcher stops a hanging `mzlab.exe` and restores the `.exe`. (3) Nightly only; time added stated in the PR.

**Out of scope.** Apple or Microsoft signing (APP-SIGN-NOTARISE).

**Follow-ups.** Closing step of the brief.
