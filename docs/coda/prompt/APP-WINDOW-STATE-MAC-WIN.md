Read docs/coda/BRIEF.md.

# APP-WINDOW-STATE-MAC-WIN: the window remembers itself on macOS and Windows

**Goal.** Run the five hand checks of PR 4476 (Limits section) in the real macOS and Windows windows and fix what differs.

**Scope.** Extend `e2e_smoke.py` (runs on every system in `desktop.yml`) with a second start that reads the window size after a first run wrote `window.json`; on Windows also a kept maximised state.

**Read first.** `docs/agenti/rust-desktop-window-state.md`, `crates/mzlab-desktop/src/window_keep.rs` (`apply`, `settle`), `crates/mzlab-desktop/tests/e2e_smoke.py`.

**Done means.** The step is green on the macOS and Windows runners, or each difference is fixed with a test.

**Out of scope.** Several windows; reopening files.

**Follow-ups.** Closing step of the brief.
