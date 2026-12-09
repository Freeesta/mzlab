Read docs/coda/BRIEF.md.

# APP-EXTERNAL-LINKS: every link of the app opens in the system browser

**Goal.** In the desktop app a click on any external link (bug report, new version, how to cite, help, catalogue sites) opens the user's default browser. Nothing navigates the app window away from the app, nothing is silently dropped.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`): 16 page scripts use `target="_blank"` or `window.open` (`grep -ln '_blank\|window.open(' mzlab/web/*.js`); the app installs no new-window or navigation handler and has no opener plugin. Other Tauri 2 apps report that WKWebView and WebKitGTK drop such requests. Not yet tried in the real mzLab window.

**Read first.** `crates/mzlab-desktop/src/startup.rs` (the window builder), `capabilities/default.json`, `tests/e2e_window.py` (real window on Linux), the Tauri docs of the pinned version for the new-window and navigation handlers of `WebviewWindowBuilder` and for `tauri-plugin-opener`.

**Scope.**
- First try: in `e2e_window.py` click one `target="_blank"` link and one `window.open`; record what happens on Linux; say in the PR body what is unknown for macOS and Windows.
- One handler in Rust, not one per link: a new-window or navigation request to `http(s)` or `mailto` outside the app's own origins is denied in the webview and handed to the system (opener plugin's Rust API, or the smallest own call if the plugin weighs much: compare with `cargo tree`). Any other scheme is refused and logged. The page gets no new permission.
- Links inside the app's own origin keep working as today.
- The CSP and the "no network from the page" rule do not change.

**Done means.** A unit test of the rule (which URLs go out, which are refused); `e2e_window.py` step: the click reaches a fake opener (an env var names a file where the URL is written) and the window URL is unchanged. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** Changing link texts; adding links.

**Follow-ups.** Closing step of the brief.
