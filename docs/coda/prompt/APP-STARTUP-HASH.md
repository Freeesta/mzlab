Read docs/coda/BRIEF.md.

# APP-STARTUP-HASH: The window opens before the web folder is hashed

**Goal.** `startup.rs` no longer hashes the whole of `<data>/web` (`update::recover` -> `validate_web`, `update.rs`) before the window opens.

**Why.** The hash of every file of the folder delays the first paint of the app on a slow disk.

**Read first.** `crates/mzlab-desktop/src/startup.rs:37`, `update.rs` (`recover`, `validate_web`).

**Done means.** 1. The check runs on a background thread after the window shows, or only when the folder changed (size and time). 2. A test: a folder with a large synthetic file does not delay `startup` beyond a stated bound. 3. A damaged folder is still repaired before it is served.

**Out of scope.** The security items of `study-security.md`.

**Follow-ups.** Closing step of the brief: delete your row and this file.
