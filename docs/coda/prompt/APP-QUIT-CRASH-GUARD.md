Read docs/coda/BRIEF.md.

# APP-QUIT-CRASH-GUARD: a new version that crashes before main

**Goal.** After an install at close, a new binary that dies before its page runs still goes back to the previous version.

**Why.** The guard (`--selfupdate-guard`) is started by the new version's `probe`, so a binary that crashes earlier is never guarded.

**Scope.** Choose the least invasive way (for example: the guard starts at close, as a detached process that waits for the user's next start by watching the trial and the unit's modification time, or a start counter in the trial that the old copy checks). State the choice and its cost in the PR. Unit tests with the fake runner; no new background process left running when the switch is off.

**Read first.** `selfupdate.rs` (`Trial`, `guard`), `selfupdate_app.rs` (`probe`, `arm_guard`, `watch_mode`), `main.rs` start.

**Done means.** `python3 tools/pre_pr.py` green. App-only: say so in the PR body.

**Out of scope.** Install at close by default.

**Follow-ups.** Closing step of the brief.
