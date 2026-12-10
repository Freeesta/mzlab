Read docs/coda/BRIEF.md.

# STORE-MSIX-E2E: prove the Microsoft Store package on a Windows runner

**Goal.** On the Windows build, sign the placeholder MSIX with a throwaway self-signed certificate, `Add-AppxPackage` it, start `mzlab.exe` through the package (and the `mzlab` alias with `cli mcp --list-tools --json`), check that the window opens a file and that `update_check` answers `store`.

**Read first.** PR 4513 (MSIX package), `.github/workflows/desktop.yml`, `crates/mzlab-desktop/tests/e2e_smoke.py`.

**Done means.** The step is green on `windows-latest`; nothing is uploaded to the Store; no certificate or secret is committed. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
