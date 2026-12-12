Read docs/coda/BRIEF.md.

# APP-INSTALLERS-E2E: installers and self-update tested by the CI

**Goal.** One chat, one PR, 4 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/APP-INSTALLERS-E2E.md`; read it first.

1. **SELFUPDATE-MAC-WIN-E2E**: `crates/mzlab-desktop/tests/e2e_selfupdate.py` runs the real self-update (forged, good, broken) only on the Linux AppImage. Run the same three cases on macOS (`.app` from `.app.tar.gz`) and Windows (NSIS passive installer, which restarts the app) in the nightly build of `desktop.yml`, with the throwaway key the job already makes.
2. **STORE-MSIX-E2E**: On the Windows build, sign the placeholder MSIX with a throwaway self-signed certificate, `Add-AppxPackage` it, start `mzlab.exe` through the package (and the `mzlab` alias with `cli mcp --list-tools --json`), check that the window opens a file and that `update_check` answers `store`.
3. **DEB-CLI-FIRST-RUN**: PR 4556 makes the Linux .deb also install the plain static `mzlab-cli`. After its first run on main, check the .deb build on the Linux job and fix the file mapping if tauri rejects it.
4. **APP-QUIT-REAL-APPIMAGE**: An e2e variant of `crates/mzlab-desktop/tests/e2e_selfupdate.py`: with the switch on and a kept download of a signed fake update, closing the window installs it; a reopen shows the new version and confirms it; a second case with a new version that never confirms ends on the previous version with `rolled.json`.

**Read first.** `docs/coda/parti/APP-INSTALLERS-E2E.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: APP-INSTALLERS-E2E`.
