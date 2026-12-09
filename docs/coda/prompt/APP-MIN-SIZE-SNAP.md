Read docs/coda/BRIEF.md.

# APP-MIN-SIZE-SNAP: the window can take half a laptop screen

**Goal.** The app window snaps to a half or a third of the screen on Windows 11 and tiles on macOS and Linux, on a 1366 x 768 or 1440 x 900 display, with a layout that still works at that width.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). `crates/mzlab-desktop/src/startup.rs` sets `min_inner_size(900, 600)`; half of a 1366 px screen is 683 px, half of 1920 px at 125 % is 768 px. Microsoft: a window snaps only if its minimum width is at most 500 effective pixels (330 advised); "if the menu appears but the window won't snap, the minimum width is too large".

**Read first.** `startup.rs`, the narrow layouts of `mzlab/web/app.css` (`max-width` media rules, `telefono.js`), `crates/mzlab-desktop/shim/desktop-titlebar.css` (header as title bar), `docs/agenti/accessibility.md` (reflow).

**Scope.**
- Measure first with Playwright on the desktop page (`tests/e2e_shim.py` harness): screenshots of the Data view with two files and of Drawing at 500, 640, 768 and 900 px wide, light and dark; list what breaks (header overflow, tabs, side panel, window buttons pushed out).
- Fix the layout between 500 and 900 px for the app: the header never wraps or hides the window buttons and the traffic-light room; the side panel collapses as on the site's narrow layout; nothing needs horizontal scrolling of the page.
- Then lower the minimum to 500 x 400 (or the smallest width the measure supports; say it). No setting.
- The site gains the same fixes where the rules are shared.

**Done means.** An e2e step asserting no horizontal overflow and visible window buttons at 500 and 683 px; before and after screenshots in the PR. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** A phone layout for the app; the Snap Layouts fly-out on the maximise button (APP-WIN-CAPTION-NATIVE).

**Follow-ups.** Closing step of the brief.
