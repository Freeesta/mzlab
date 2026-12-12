# APP-INSTALLERS-E2E: parts

The full prompts of the rows merged into `APP-INSTALLERS-E2E` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/APP-INSTALLERS-E2E.md`.

## SELFUPDATE-MAC-WIN-E2E: Test the app's self-update on macOS and Windows

**Goal.** `crates/mzlab-desktop/tests/e2e_selfupdate.py` runs the real self-update (forged, good, broken) only on the Linux AppImage. Run the same three cases on macOS (`.app` from `.app.tar.gz`) and Windows (NSIS passive installer, which restarts the app) in the nightly build of `desktop.yml`, with the throwaway key the job already makes.

**Read first.** `docs/agenti/rust-desktop-selfupdate.md`, `crates/mzlab-desktop/src/selfupdate.rs`, `src/selfupdate_app.rs`, `.github/workflows/desktop.yml`.

**Done means.** (1) The test drives the app without tauri-driver where there is none (macOS): `MZLAB_SELFUPDATE_TEST_ENDPOINT` plus a way to start the install that only a test build has, or the page via the app's own automation. (2) Windows: the watcher stops a hanging `mzlab.exe` and restores the `.exe`. (3) Nightly only; time added stated in the PR.

**Out of scope.** Apple or Microsoft signing (APP-SIGN-NOTARISE).

**Follow-ups.** Closing step of the brief.

## STORE-MSIX-E2E: prove the Microsoft Store package on a Windows runner

**Goal.** On the Windows build, sign the placeholder MSIX with a throwaway self-signed certificate, `Add-AppxPackage` it, start `mzlab.exe` through the package (and the `mzlab` alias with `cli mcp --list-tools --json`), check that the window opens a file and that `update_check` answers `store`.

**Read first.** PR 4513 (MSIX package), `.github/workflows/desktop.yml`, `crates/mzlab-desktop/tests/e2e_smoke.py`.

**Done means.** The step is green on `windows-latest`; nothing is uploaded to the Store; no certificate or secret is committed. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## DEB-CLI-FIRST-RUN: first real build of the .deb with the plain CLI

**Goal.** PR 4556 makes the Linux .deb also install the plain static `mzlab-cli`. After its first run on main, check the .deb build on the Linux job and fix the file mapping if tauri rejects it.

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** The Linux job is green; `dpkg -c` lists `mzlab-cli`; the CLI runs without GTK on a clean container. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.

## APP-QUIT-REAL-APPIMAGE: prove install-at-close on a real AppImage

**Goal.** An e2e variant of `crates/mzlab-desktop/tests/e2e_selfupdate.py`: with the switch on and a kept download of a signed fake update, closing the window installs it; a reopen shows the new version and confirms it; a second case with a new version that never confirms ends on the previous version with `rolled.json`.

**Why.** APP-UPDATE-ON-QUIT was proved only with unit tests and a fake runner (no real window).

**Scope.** Test only, plus any bug it finds. Linux AppImage in CI; say which platforms stay untested.

**Read first.** `selfupdate_quit.rs`, `selfupdate_app.rs` (`guard_mode`, `arm_guard`), the existing `e2e_selfupdate.py` harness (test endpoint `MZLAB_SELFUPDATE_TEST_ENDPOINT`), `docs/agenti/rust-desktop-selfupdate.md`.

**Done means.** The new e2e is a step of the desktop CI job; `python3 tools/pre_pr.py` green.

**Out of scope.** Changing the default.

**Follow-ups.** Closing step of the brief.
