Read docs/coda/BRIEF.md.

# APP-WINDOW-SMOKE: one smoke test of the real app window on Linux

**Goal.** In the existing Linux `build` job of `desktop.yml` (no new job), after the installer: start the built binary under `xvfb-run` through `tauri-driver` + WebKitWebDriver (package `webkit2gtk-driver`) and assert that the page's engine starts (`window.MZLAB_RUST`, no "this browser is too old"), one LR mzML opens and its TIC is drawn. Reuse the driver of `tools/measure_old_pc_app.py` (`--size small --configs 4c:0:1` already does this, without limits).

**Why.** The Linux app shipped with `navigator.storage` and OPFS off (WebKitGTK default), so its engine never started, and nothing saw it: `e2e_shim.py` drives the page in Chromium, never the real webview. APP-OLD-PC-MEASURE fixed it (`crates/mzlab-desktop/src/webkit_features.rs`).

**Read first.** `docs/agenti/rust-desktop.md`, `docs/agenti/requirements.md` (Desktop app section), `.github/workflows/desktop.yml`, `tools/measure_old_pc_app.py`.

**Done means.** The step fails when the engine does not start (check it once by reverting the fix locally); it adds under 2 minutes to the job; documented in `rust-desktop.md` and `test.md`.

**Out of scope.** macOS and Windows windows (WebDriver differs); a required check.

**Follow-ups.** Closing step of the brief.
