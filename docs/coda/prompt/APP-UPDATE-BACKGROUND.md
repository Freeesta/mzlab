Read docs/coda/BRIEF.md.

# APP-UPDATE-BACKGROUND: download the new app version in the background

**Goal.** When the desktop app finds a newer signed release, it downloads and verifies it in the background, then shows a small box "Ready to install" with a filled progress bar and one button "Install and relaunch". The click only installs and relaunches: no waiting for the download.

**Why.** Owner decision (8 Dec 2026, TeamViewer-like update). Today `selfupdate_install` downloads only after the click (`aggiorna-app.js` shows MB as text) and the user waits with the app stopped; with weekly releases this happens every week.

**Read first.** `crates/mzlab-desktop/src/selfupdate_app.rs` (`check`, `download` then `install(bytes)` are already separate), `selfupdate.rs` (backup, watcher, rollback), `mzlab/web/aggiorna-app.js`, `aggiorna.js`, `docs/agenti/rust-desktop-selfupdate.md`, tests `crates/mzlab-desktop/tests/e2e_selfupdate.py`, `tests_e2e/e2e_aggiorna.py`, `fake_tauri.js`.

**Scope.**
- Rust: `selfupdate_prefetch` downloads after the daily check (low priority, one at a time, resumes or restarts on the next check if interrupted), keeps the signed bytes in the app data folder (`selfupdate/pending/<version>`), checks the signature as the updater does, emits `selfupdate-progress {bytes,total}` and `selfupdate-ready {version}`. `selfupdate_install` uses the pending file when present and valid, else downloads as today. Old pending versions are deleted.
- Page: the box shows a real progress bar (percent from `total`), then "Ready to install" and the button; `lang/` keys only. Closing the box does not delete the download.
- Settings switch "Download updates in the background" (on by default), stored like the other `qqq.*` switches; off = today's behaviour.
- Logged: every automatic download (version, size, result) in the app log.
- Rollback and watcher untouched; `.deb` and builds without the key keep the download link.

**Done means.** e2e with the fake updater: box goes progress → ready → install without a second download; e2e_selfupdate on a real AppImage still green; unit tests for pending-file validity (bad signature, partial file, older version). `python3 tools/pre_pr.py` green. Parity: app-only by nature (the site updates through its own service worker); say so in the PR body.

**Out of scope.** The status-bar chip (APP-UPDATE-STATUS-CHIP), relaunch safety (APP-UPDATE-SAFE-RELAUNCH), install on quit.

**Follow-ups.** Closing step of the brief.
