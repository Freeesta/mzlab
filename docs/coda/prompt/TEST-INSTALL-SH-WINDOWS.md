Read docs/coda/BRIEF.md.

# TEST-INSTALL-SH-WINDOWS: `tests/test_install_sh.py` passes on the Windows runner of the nightly

**Goal.** The nightly `notte.yml` Windows job runs `tests/test_install_sh.py` and it fails there: the harness is written for a POSIX box. It builds a sandbox `PATH` of symlinks to the system tools (`os.symlink` needs a privilege on Windows), writes a fake `uname` whose shebang is `#!{SHELL}` with `SHELL = shutil.which("dash") or shutil.which("sh")` (a Windows path that no shebang line can use), and runs `tools/install.sh` through that. The script itself is POSIX and is meant for macOS and Linux; the test must still run, never be skipped.

**Why.** The owner's decision of 28 Nov (triage of nightly run 46135640924): run the POSIX harness through a real bash (Git Bash is on the Windows runner), or make the harness path-agnostic. No skip, no xfail, same assertions (asset choice, SHA256SUMS check, distinct exit codes, nothing installed on a failure).

**Read first.** `tests/test_install_sh.py` (`TOOLS`, `SHELL`, `tool`, the sandbox builder, the fake `uname`), `tools/install.sh`, `.github/workflows/notte.yml` (the Windows jobs), `docs/agenti/test.md`.

**Done means.** 1. On Windows the test finds Git's `bash.exe` (for example next to `git.exe`, never the WSL launcher in `System32`) and runs `install.sh` through it with a `PATH` of the Git `usr/bin` tools; the fake `uname` is a script that bash runs, so no shebang path is needed. Copies stand in for the symlinks when `os.symlink` is refused. 2. File paths given to the script and to the fake HTTP server are the POSIX form Git Bash understands (`Path.as_posix()` and the `/c/...` form, not `C:\...`). 3. The nightly Windows job runs the file green; show the run in the PR body. 4. Linux and macOS behaviour is unchanged (same code path there).

**Out of scope.** Making `install.sh` itself run in PowerShell (a Windows install goes through the desktop installer); any change to the asserted behaviour.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
