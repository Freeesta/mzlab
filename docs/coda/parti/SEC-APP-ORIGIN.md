# SEC-APP-ORIGIN: parts

The full prompts of the rows merged into `SEC-APP-ORIGIN` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/SEC-APP-ORIGIN.md`.

## SEC-APP-PATHS: the window can only open files the user gave it

**Goal.** Close S1 and S2 of `docs/agenti/study-security.md`. (1) `register_paths` (`crates/mzlab-desktop/src/pick.rs`) registers any path string the page sends, so script in the window could read any file of the user through `mzlab://localhost/file?id&off&len`. Keep the paths of the native drag-drop event (`WindowEvent::DragDrop`) in Rust, and let `register_paths` accept only a path in that set (consume it on use; empty set = nothing). The page's drop handler (`crates/mzlab-desktop/shim/desktop-shim.js`) still calls it with the same paths. (2) The window has no navigation rule and every `mzlab://` answer carries `Access-Control-Allow-Origin: *`: allow only the app origin in `on_navigation` (external links already go to the system browser, PR 4442) and answer with the app origin. (3) S6: the assistant request path per provider is fixed on the Rust side; the page may set only the message fields.

**Read first.** `docs/agenti/rust-desktop.md`, `pick.rs`, `main.rs` (window setup), `protocol.rs`, `llm.rs`, `tests/fake_tauri.js`, `tests/e2e_window.py` (uses `register_paths` as a drop), `tools/measure_old_pc_app.py`.

**Done means.** unit tests: a path never dropped is refused, a dropped one registers once; the protocol answer names the app origin; the real-window e2e still opens files by a drop (its fake drop must now emit the event, not call the command with free strings). `python3 tools/pre_pr.py` green; the window e2e named in `docs/agenti/test.md` run where a display exists, or its result stated as not run.

**Out of scope.** The web-part signature (SEC-WEB-MANIFEST-SIGN); CSP `blob:` (SEC-CSP-BLOB).

**Follow-ups.** Closing step of the brief.

## SEC-CSP-BLOB: no `blob:` in `script-src` of the app window

**Goal.** The CSP of the site (`mzlab/web/index.html`) and the app (`crates/mzlab-desktop/tauri.conf.json`) allows `blob:` in `script-src`: a page-controlled `blob:` URL can run as script, the channel that turns an HTML injection into the file-reading routes of the app window. Find every `blob:` script use (workers are `worker-src`, which is separate; look for `new Worker(blobUrl)` being the only legitimate use, and for `import()` or `<script src=blob:>`), replace them with same-origin files, and drop `blob:` from `script-src` in both CSPs (`python3 tools/csp_hash.py` regenerates the hashes). Also try `style-src 'unsafe-inline'`: list what needs it and move it to classes if few.

**Read first.** `docs/agenti/study-security.md` ("Clean areas", CSP), `tools/csp_hash.py`, `tests/test_llm_csp.py`.

**Done means.** no `blob:` in either `script-src`; the e2e of the site and of the window run (workers, Draw frame, 3D view, export) show no CSP violation in the console; a test pins the two policies. `python3 tools/pre_pr.py` green.

**Out of scope.** Moving to nonces; `connect-src`.

**Follow-ups.** Closing step of the brief.
