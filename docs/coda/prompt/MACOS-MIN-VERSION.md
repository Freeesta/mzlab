Read docs/coda/BRIEF.md.

# MACOS-MIN-VERSION: the macOS app declares the macOS it really needs

**Goal.** Set `bundle.macOS.minimumSystemVersion` to `"11.0"` in `crates/mzlab-desktop/tauri.conf.json`, so the `.dmg` refuses macOS 10.13-10.15 with the system's own message instead of opening a page that cannot run.

**Why.** `docs/agenti/requirements.md` (Gaps): the bundle declares Tauri's default 10.13, but the page in the app needs the WebKit of Safari 16.4 (SIMD `.wasm`, `:has()`), which Apple ships only for macOS 11 and later; the arm64 half is already 11.0.

**Read first.** `docs/agenti/requirements.md`, `docs/agenti/rust-desktop.md`, `.github/workflows/desktop.yml` (macOS job).

**Done means.** `LSMinimumSystemVersion` of the built `.app` (`Info.plist`) is 11.0, checked by a test that reads `tauri.conf.json` (pattern `crates/mzlab-desktop/tests/opening.rs`); `requirements.md` Gaps line removed and the table cell cites the setting.

**Out of scope.** Signing and notarisation; the Windows and Linux bundles.

**Follow-ups.** Closing step of the brief.
