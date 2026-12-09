Read docs/coda/BRIEF.md.

# APP-UPDATE-SAFE-RELAUNCH: relaunch without losing work

**Goal.** "Install and relaunch" never cuts a running job: if a conversion, an index build, a Flow run or a feature detection is running, the app asks "Wait and install when done" / "Install now (stops N jobs)" / "Later". After the relaunch the same files are open again.

**Why.** Owner decision (8 Dec 2026, TeamViewer-like update). Today `selfupdate_install` exits 400 ms after the install starts, whatever is running.

**Read first.** `crates/mzlab-desktop/src/selfupdate_app.rs` (`selfupdate_install`, `on_before_exit`), `conv_queue.rs`, `flow_live.rs`, `feat_progress.rs` (find how running jobs are known; `engine_lock.rs`), `main.rs` (`update_restart`), how the page restores open files after a normal restart (grep "restore" / OPFS registry), `tests/flow_nat_restart.rs`.

**Scope.**
- One Rust function "busy jobs" (kind and count) used by the install command; `--json`-style answer to the page.
- "Wait": the install starts by itself when the last job ends, with the chip showing "Installs when the current job ends".
- Reopen: the list of open files (paths and kinds, no data) is saved before the install and reopened by the new version once; if a file is gone, a note lists it. Reuse the existing restore path if there is one.
- Every choice logged in the app log.

**Done means.** Rust tests for busy-job detection; e2e with the fake updater: running fake job → dialog → wait → install; reopen after relaunch. `python3 tools/pre_pr.py` green. App-only by nature: say so in the PR body.

**Out of scope.** Install on quit (APP-UPDATE-ON-QUIT).

**Follow-ups.** Closing step of the brief.
