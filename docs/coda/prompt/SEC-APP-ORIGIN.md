Read docs/coda/BRIEF.md.

# SEC-APP-ORIGIN: app opens only dropped files, app origin only, no blob: in script-src

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/SEC-APP-ORIGIN.md`; read it first.

1. **SEC-APP-PATHS**: Close S1 and S2 of `docs/agenti/study-security.md`. (1) `register_paths` (`crates/mzlab-desktop/src/pick.rs`) registers any path string the page sends, so script in the window could read any file of the user through `mzlab://localhost/file?id&off&len`. Keep the paths of the native drag-drop event (`WindowEvent::DragDrop`) in Rust, and let `register_paths` accept only a path in that set (consume it on use; empty set = nothing). The page's drop handler (`crates/mzlab-desktop/shim/desktop-shim.js`) still calls it with the same paths. (2) The window has no navigation rule and every `mzlab://` answer carries `Access-Control-Allow-Origin: *`: allow only the app origin in `on_navigation` (external links already go to the system browser, PR 4442) and answer with the app origin. (3) S6: the assistant request path per provider is fixed on the Rust side; the page may set only the message fields.
2. **SEC-CSP-BLOB**: The CSP of the site (`mzlab/web/index.html`) and the app (`crates/mzlab-desktop/tauri.conf.json`) allows `blob:` in `script-src`: a page-controlled `blob:` URL can run as script, the channel that turns an HTML injection into the file-reading routes of the app window. Find every `blob:` script use (workers are `worker-src`, which is separate; look for `new Worker(blobUrl)` being the only legitimate use, and for `import()` or `<script src=blob:>`), replace them with same-origin files, and drop `blob:` from `script-src` in both CSPs (`python3 tools/csp_hash.py` regenerates the hashes). Also try `style-src 'unsafe-inline'`: list what needs it and move it to classes if few.

**Read first.** `docs/coda/parti/SEC-APP-ORIGIN.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: SEC-APP-ORIGIN`.
