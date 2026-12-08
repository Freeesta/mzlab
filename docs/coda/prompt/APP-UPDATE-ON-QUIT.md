Read docs/coda/BRIEF.md.

# APP-UPDATE-ON-QUIT: install a ready update when the app closes

**Goal.** A settings switch "Install updates when I close mzLab" (off by default). When on and a verified download is pending, closing the app installs it, and the next start is the new version, with the same rollback watcher as "Install and relaunch".

**Why.** Owner decision (8 Dec 2026, TeamViewer-like update): users who never click still get weekly releases.

**Read first.** `crates/mzlab-desktop/src/selfupdate_app.rs`, `selfupdate.rs` (trial, watcher, `LIMIT`), the pending download of APP-UPDATE-BACKGROUND, busy jobs of APP-UPDATE-SAFE-RELAUNCH, Tauri close/exit events in `main.rs`, `docs/agenti/rust-desktop-selfupdate.md`.

**Scope.**
- On window close with a pending valid download and no busy job: backup, start the watcher in "do not launch" mode, install, exit. The watcher's rollback check runs at the next start instead (new trial state `install_on_quit`); a new version that does not boot goes back as today.
- Windows: the NSIS installer must run passive and not relaunch the app; macOS and AppImage: file swap only. Check each with the existing e2e harness where possible; state untested platforms in the PR body.
- Busy job at close: no install, logged.
- Settings switch with `lang/` keys; logged in the app log.

**Done means.** Unit tests for the new trial state and rollback at next start; e2e_selfupdate variant on a real AppImage: close → reopen shows the new version; bad new version rolls back. `python3 tools/pre_pr.py` green.

**Out of scope.** Turning it on by default (owner decision after a few weeks of use).

**Follow-ups.** Closing step of the brief.
