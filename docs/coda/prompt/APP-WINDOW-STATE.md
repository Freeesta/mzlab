Read docs/coda/BRIEF.md.

# APP-WINDOW-STATE: the window remembers size, place and maximised state

**Goal.** The app opens where and how it was closed: size, position, monitor, maximised or full screen. The first start ever opens centred at a size that fits the screen.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). HIG Launching: "display windows in the same state and location in which people left them". Today `crates/mzlab-desktop/src/startup.rs` always asks for 1400 x 900, which is larger than a 1366 x 768 laptop screen, and nothing is saved.

**Read first.** `startup.rs`, `libraries.rs` (`Config`, `config.json`), `open.rs::run_event` (exit path), PR 4393 `quit_guard.rs` if merged, Tauri's `tauri-plugin-window-state` (flags, denylist) against the pinned Tauri version.

**Scope.**
- Prefer the official plugin if `cargo tree` shows it adds no heavy dependency; otherwise about 80 lines of own code saving to `config.json` on move, resize (debounced) and close. Say which and why.
- Restore rules, as a pure tested function: a saved rectangle that is no longer on any monitor (screen unplugged, resolution changed) is moved back into the nearest work area; never smaller than the minimum size; maximised and full screen restored as states, with the normal size kept underneath.
- First start: 80 % of the work area, at most 1400 x 900, centred.
- macOS: the traffic-light position set in `startup.rs` still holds after restore; Windows and Linux: the page's maximise icon (`desktop-shim.js` `paint`) is right at start.
- Not a setting; nothing to ask the user.

**Done means.** Unit tests of the restore function (off-screen, too small, two monitors, first start). `e2e_window.py` step on Linux: resize, close, reopen, same size. Hand-check lines for macOS and Windows in the PR body. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** Reopening files (APP-RESUME-SESSION); several windows.

**Follow-ups.** Closing step of the brief.
