Read docs/coda/BRIEF.md.

# APP-START-NO-FLASH: the window appears in its final colours

**Goal.** At start the window is never white for a moment in dark theme (nor dark in light theme): its native background is the page background of the saved theme from the first frame, and native parts (title bar on macOS, file dialogs, the scroll bars) follow the app theme.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). HIG Launching: "people may experience an unpleasant flash" when the first frame differs from the first screen. `crates/mzlab-desktop/src/startup.rs` builds the window with no background colour and no theme; the page sets its background only once `index.html` is parsed, and the theme lives in the webview's localStorage (`mzlab.prefs`), which Rust cannot read at start. The cold start also loads the page twice.

**Read first.** `startup.rs`, the `<!--tema-->` block of `mzlab/web/index.html` (colours `#f7f7f5` light, `#14171b` dark), `settings.js` (`uipApply`), `libraries.rs` (`Config`), `shim/desktop-shim.js` (cold start and reload), Tauri's `background_color`, `theme` and `visible` window options in the pinned version.

**Scope.**
- The page tells Rust the effective theme (light / dark / auto) whenever it changes; Rust keeps it in `config.json` and calls the window's set-theme; at start the builder gets `theme` and `background_color` from it (auto = the system's).
- Record a start in dark theme before and after (frames from `e2e_window.py` under xvfb, or screenshots at 50 ms steps); if a flash remains, build the window hidden and show it at the page's first paint, with a 1.5 s fallback so a broken page still shows a window.
- The second load of the cold start must not flash either: same background on both.
- The two colours come from one place shared with `index.html` (a test compares them).

**Done means.** Test that the stored theme round-trips and that the colours match `index.html`; before / after frames in the PR. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** A splash screen; changing the default theme (APP-THEME-DEFAULT-AUTO); start-up time itself.

**Follow-ups.** Closing step of the brief.
