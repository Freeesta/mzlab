Read docs/coda/BRIEF.md.

# APP-QUIT-REAL-WINDOW: try the close question in a real app window

**Goal.** A test in the real window (tauri-driver, `crates/mzlab-desktop/tests/e2e_window.py`) that draws a molecule, asks the app to quit and sees the «Your drawing is not saved» dialog, then Cancel keeps the app open and «without saving» closes it.

**Why.** The Draw quit guard (`quit_guard.rs`) was checked only by a Rust rule test, a node test with a fake Tauri and a compile check; no real window was driven. Cmd+Q on macOS could not be tried at all.

**Read first.** `docs/agenti/drawing-unsaved.md`, `quit_guard.rs`, `e2e_window.py`, memory notes on driving the app in the cloud (`tools/measure_old_pc_app.py`).

**Scope.**
- Linux window: window close and an app exit request (`app.exit` with no code from a test hook only under the smoke flag).
- macOS Cmd+Q and the Quit menu item: write the exact hand check for the owner and run it on the owner Mac if one is available; state in the PR what stayed untried.

**Done means.** The e2e passes in the `build (Linux)` job; the hand check is written in `docs/agenti/drawing-unsaved.md`. `python3 tools/pre_pr.py` green.

**Out of scope.** New dialogs.

**Follow-ups.** Closing step of the brief.
